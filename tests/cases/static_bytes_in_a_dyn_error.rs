// An error keeps an identifier whose bytes are there for good, in a struct that lends bytes elsewhere, and is itself kept as
// a `dyn Error`: by a command that is taken out of its place, and in a shared slot. Its `fmt` walks the bytes one by one.
use std::error::Error;
use std::fmt;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy)]
struct Input<'a> {
    bytes: &'a [u8],
}

#[derive(Clone, Copy)]
struct Purpose<'a> {
    oid: Input<'a>,
}

impl<'a> Purpose<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Purpose { oid: Input { bytes } }
    }
}

// The last byte is no part of what is compared.
impl PartialEq for Purpose<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.oid.bytes[..2] == other.oid.bytes[..2]
    }
}

impl Eq for Purpose<'_> {}

struct Decoder<'a> {
    encoded: &'a [u8],
    left: Option<usize>,
    first: bool,
}

impl<'a> Decoder<'a> {
    fn new(encoded: &'a [u8]) -> Self {
        Decoder { encoded, left: None, first: true }
    }
}

impl Iterator for Decoder<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(next) = self.left.take() {
            return Some(next);
        }
        let mut cur = 0;
        for (i, &byte) in self.encoded.iter().enumerate() {
            cur = (cur << 7) + usize::from(byte & 0x7f);
            if byte & 0x80 > 0 {
                continue;
            }
            self.encoded = &self.encoded[i + 1..];
            if !self.first {
                return Some(cur);
            }
            self.first = false;
            self.left = Some(cur % 40);
            return Some(cur / 40);
        }
        None
    }
}

impl fmt::Debug for Purpose<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Purpose(")?;
        let decoder = Decoder::new(self.oid.bytes);
        for (i, part) in decoder.enumerate() {
            if i > 0 {
                write!(f, ".")?;
            }
            write!(f, "{part}")?;
        }
        write!(f, ")")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Usage {
    Required(Purpose<'static>),
    IfPresent(Purpose<'static>),
}

impl Usage {
    fn id(&self) -> Purpose<'static> {
        match self {
            Self::Required(id) => *id,
            Self::IfPresent(id) => *id,
        }
    }
}

const SERVER: &[u8] = &[43, 6, 1, 129, 5];

#[derive(Clone, PartialEq, Eq)]
struct Context {
    required: Usage,
    present: Vec<Vec<usize>>,
}

impl fmt::Debug for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("Context");
        builder.field(
            "required",
            match &self.required {
                Usage::Required(inner) => inner,
                Usage::IfPresent(inner) => inner,
            },
        );
        builder.field("present", &self.present);
        builder.finish()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Failed {
    Expired,
    Missing(Context),
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl Error for Failed {}

fn check(given: &[u8], required: Usage) -> Result<u8, Failed> {
    if given.is_empty() {
        return Err(Failed::Expired);
    }
    let id = Purpose::new(given);
    if given.len() > 2 && id == required.id() {
        return Ok(given[0]);
    }
    Err(Failed::Missing(Context { required, present: vec![Decoder::new(given).collect()] }))
}

#[derive(Default)]
struct Command {
    name: String,
    failed: Option<Box<dyn Error>>,
}

impl Command {
    fn build(&mut self) {
        let old = std::mem::take(self);
        *self = Command { name: format!("{}!", old.name), failed: old.failed };
    }
}

struct Shared {
    last: Mutex<Option<Failed>>,
}

fn main() {
    let shared = Arc::new(Shared { last: Mutex::new(None) });
    let usages = [Usage::Required(Purpose::new(SERVER)), Usage::IfPresent(Purpose::new(&[43, 6, 9]))];
    println!("{} {}", usages[0] == usages[1], Usage::Required(usages[1].id()) == usages[0]);
    for given in [&[][..], &[43, 6, 7], &[42, 3, 130, 1]] {
        let mut command = Command { name: "c".to_string(), failed: None };
        match check(given, usages[given.len() % 2]) {
            Ok(n) => println!("{n}"),
            Err(e) => {
                *shared.last.lock().unwrap() = Some(e.clone());
                command.failed = Some(Box::new(e));
            }
        }
        command.build();
        println!("{} {:?}", command.name, command.failed.map(|e| e.to_string()));
    }
    let shown = shared.clone();
    let seen = std::thread::spawn(move || {
        let last = shown.last.lock().unwrap().clone();
        format!("{last:?}")
    })
    .join()
    .unwrap();
    println!("{seen}");
}
