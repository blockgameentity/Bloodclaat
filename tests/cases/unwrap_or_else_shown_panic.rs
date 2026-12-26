//! `unwrap_or_else` with a closure that only panics, with a message that formats a type's own way.
use std::fmt;

#[derive(Clone, Copy)]
struct Type(u32);

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "type {}", self.0)
    }
}

#[derive(Debug, Clone, Copy)]
struct SignalId(u32);

fn parse(name: &str, type_: Type) -> Option<(SignalId, Option<u32>)> {
    if name.is_empty() { None } else { Some((SignalId(type_.0 + name.len() as u32), None)) }
}

fn one(name: &str, type_: Type) -> SignalId {
    let type_ = &type_;
    parse(name, *type_).map(|p| p.0).unwrap_or_else(|| panic!("Signal '{name}' of type '{type_}' not found"))
}

pub fn run() -> String {
    let type_ = Type(4);
    let name = "ab";
    let (id, detail) = parse(name, type_).unwrap_or_else(|| {
        panic!("Signal '{}' of type '{}' not found", name, type_)
    });
    format!("{id:?} {detail:?} {:?}", one("c", type_))
}
