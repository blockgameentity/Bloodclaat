//! An `Option` of a lent pair taken apart by its patterns, the second part an `Option` too.
use std::fmt::Write;

fn attr(out: &mut String, ns: Option<&(String, Option<String>)>) {
    match ns {
        Some((uri, Some(prefix))) => {
            write!(out, " xmlns:{prefix}=\"{uri}\"").unwrap();
        }
        Some((uri, None)) => {
            write!(out, " xmlns=\"{uri}\"").unwrap();
        }
        None => {}
    }
}

pub struct Schema {
    ns: Option<(String, Option<String>)>,
}

pub fn run() -> String {
    let mut out = String::new();
    let all = [
        Schema { ns: Some(("u".into(), Some("p".into()))) },
        Schema { ns: Some(("v".into(), None)) },
        Schema { ns: None },
    ];
    for s in &all {
        attr(&mut out, s.ns.as_ref());
    }
    out
}
