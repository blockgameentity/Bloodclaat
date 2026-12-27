//! A lent list out of an `Option<Vec<_>>`, or an empty one or a constant in its place, as
//! rustls' handshake code reads extensions; and a `let .. else` whose panic says what it met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    X509,
    Raw,
}

const ALL: &[Kind] = &[Kind::X509, Kind::Raw];

pub struct Hello {
    kinds: Option<Vec<Kind>>,
}

fn raw_in(kinds: &[Kind], or: bool) -> bool {
    kinds.contains(&Kind::Raw) || or
}

impl Hello {
    fn has_raw(&self) -> bool {
        let kinds = self.kinds.as_deref().unwrap_or_default();
        raw_in(kinds, false)
    }
    fn listed(&self) -> String {
        let mut out = String::new();
        for k in self.kinds.as_deref().unwrap_or(ALL) {
            out.push_str(&format!("{:?};", *k));
        }
        out
    }
}

fn sum(of: &[u8]) -> u32 {
    of.iter().map(|b| u32::from(*b)).sum()
}

fn context(of: Option<&[u8]>) -> u32 {
    sum(of.unwrap_or(&[]))
}

pub struct Group {
    p: Vec<u8>,
}

fn group(of: Option<&Group>, why: &Kind) -> usize {
    let Some(g) = of else {
        panic!("no group for {:?}", why);
    };
    g.p.len()
}

pub fn run() -> String {
    let some = Hello { kinds: Some(vec![Kind::X509]) };
    let raw = Hello { kinds: Some(vec![Kind::Raw]) };
    let none = Hello { kinds: None };
    let mut out = format!("{} {} {} ", some.has_raw(), raw.has_raw(), none.has_raw());
    out.push_str(&format!("{} {} ", some.listed(), none.listed()));
    out.push_str(&format!("{} {} ", context(Some(&[1, 2])), context(None)));
    out.push_str(&format!(" {}", group(Some(&Group { p: vec![1] }), &Kind::Raw)));
    out
}
