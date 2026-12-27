// An enum kept in a cell, one of whose variants holds a struct with lent bytes, as webpki's list of revoked
// certificates is owned or borrowed: a cell keeps no view, so the variant has the parts of the struct.
use std::sync::{Arc, Mutex, Weak};

#[derive(Clone, Copy, Debug)]
pub struct When(u64);

#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    value: &'a [u8],
}

impl<'a> Input<'a> {
    pub fn from(value: &'a [u8]) -> Self {
        Input { value }
    }
    pub fn len(&self) -> usize {
        self.value.len()
    }
    pub fn as_slice_less_safe(&self) -> &'a [u8] {
        self.value
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Signed<'a> {
    data: Input<'a>,
    by: Input<'a>,
}

/// More parts than Blood shows of a tuple.
#[derive(Clone, Debug)]
pub struct Lent<'a> {
    signed: Signed<'a>,
    issuer: Input<'a>,
    point: Option<Input<'a>>,
    update: When,
    revoked: Input<'a>,
}

impl Lent<'_> {
    fn find(&self, b: u8) -> Option<usize> {
        self.signed.data.value.iter().position(|x| *x == b)
    }
}

#[derive(Clone, Debug)]
pub struct Own {
    data: Vec<u8>,
    issuer: Vec<u8>,
    point: Option<Vec<u8>>,
    update: u64,
}

#[derive(Clone, Debug)]
pub enum List<'a> {
    Owned(Own),
    Borrowed(Lent<'a>),
    Short(u8, Input<'a>),
}

impl<'a> From<Lent<'a>> for List<'a> {
    fn from(l: Lent<'a>) -> Self {
        Self::Borrowed(l)
    }
}

impl List<'_> {
    pub fn issuer(&self) -> &[u8] {
        match self {
            List::Owned(l) => l.issuer.as_ref(),
            List::Borrowed(l) => l.issuer.as_slice_less_safe(),
            List::Short(..) => &[],
        }
    }
    pub fn point(&self) -> Option<&[u8]> {
        match self {
            List::Owned(l) => l.point.as_deref(),
            List::Borrowed(l) => l.point.map(|p| p.as_slice_less_safe()),
            List::Short(_, p) => Some(p.as_slice_less_safe()),
        }
    }
    pub fn find(&self, b: u8) -> Option<usize> {
        match self {
            List::Owned(l) => l.data.iter().position(|x| *x == b),
            List::Borrowed(l) => l.find(b),
            List::Short(n, p) => (p.len() > *n as usize).then_some(0),
        }
    }
    pub fn update(&self) -> u64 {
        if let List::Borrowed(l) = self { l.update.0 + l.signed.by.len() as u64 + l.revoked.len() as u64 } else if let List::Owned(l) = self { l.update } else { 0 }
    }
}

pub trait Verifier: Send + Sync {
    fn verify(&self, b: u8) -> bool;
}

pub struct ByLists {
    lists: Vec<List<'static>>,
}

impl Verifier for ByLists {
    fn verify(&self, b: u8) -> bool {
        self.lists.iter().any(|l| l.find(b).is_some())
    }
}

/// What was verified before, and by whom.
pub struct Session {
    by: Weak<dyn Verifier>,
    seen: Mutex<Vec<List<'static>>>,
}

fn lent(all: &'static [u8], point: bool) -> Lent<'static> {
    let signed = Signed { data: Input::from(&all[..3]), by: Input::from(&all[3..4]) };
    Lent { signed, issuer: Input::from(&all[4..]), point: point.then(|| Input::from(&all[1..2])), update: When(7), revoked: Input::from(&all[..2]) }
}

pub fn run() -> String {
    let own = Own { data: vec![1, 2], issuer: vec![3], point: Some(vec![4, 5]), update: 6 };
    let lists = vec![List::Owned(own), lent(b"abcdefg", true).into(), List::Short(1, Input::from(b"xy"))];
    let mut out = format!("{lists:?}");
    let by: Arc<dyn Verifier> = Arc::new(ByLists { lists: lists.clone() });
    let session = Session { by: Arc::downgrade(&by), seen: Mutex::new(lists) };
    session.seen.lock().unwrap().push(List::Borrowed(lent(b"mnopq", false)));
    for l in session.seen.lock().unwrap().iter() {
        out.push_str(&format!("\n{:?} {:?} {:?} {}", l.issuer(), l.point(), l.find(b'b'), l.update()));
    }
    let known = session.by.upgrade().map(|v| (v.verify(b'c'), v.verify(b'z')));
    format!("{out}\n{known:?}")
}
