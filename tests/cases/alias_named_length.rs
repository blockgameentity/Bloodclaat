// A type alias that fills a length in by a constant's name, as jiff's `Abbreviation`: the struct is copied
// for the constant's value, in a field, a variant and an answer.
mod sizes {
    pub const SHORT: usize = 6;
    pub const LONG: usize = 4 * SHORT;
    pub type Name = super::Small<SHORT>;
    pub type Id = super::Small<{ LONG }>;
}

use sizes::{Id, Name};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Small<const MAX: usize> {
    bytes: [u8; MAX],
    len: u8,
}

impl<const MAX: usize> Small<MAX> {
    fn new(text: &str) -> Option<Small<MAX>> {
        if text.len() > MAX {
            return None;
        }
        let mut bytes = [0; MAX];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Some(Small { bytes, len: text.len() as u8 })
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap()
    }
}

#[derive(Clone, Debug)]
struct Zone {
    std: Name,
    dst: Option<Name>,
}

#[derive(Debug)]
enum Env {
    Posix(Zone),
    Known(Id),
}

fn parse(text: &str) -> Option<Env> {
    if text.contains('/') {
        return Id::new(text).map(Env::Known);
    }
    let mut parts = text.split(' ');
    let std = Name::new(parts.next()?)?;
    let dst = match parts.next() {
        Some(part) => Some(Name::new(part)?),
        None => None,
    };
    Some(Env::Posix(Zone { std, dst }))
}

fn show(env: &Env) -> String {
    match env {
        Env::Posix(zone) => match &zone.dst {
            Some(dst) => format!("{}+{}", zone.std.as_str(), dst.as_str()),
            None => zone.std.as_str().to_string(),
        },
        Env::Known(id) => id.as_str().to_string(),
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for text in ["NZST NZDT", "UTC", "Pacific/Auckland", "TOOLONGNAME", "a/very/long/name/of/a/time/zone"] {
        match parse(text) {
            Some(env) => out.push_str(&show(&env)),
            None => out.push_str("none"),
        }
        out.push('\n');
    }
    out.push_str(&format!("{:?}\n", Name::new("UTC")));
    out
}
