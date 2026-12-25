// The greater of two values of an enum with a derived order, and text seen as an `OsStr`, as clap's
// `MatchedArg` uses them.
use std::ffi::{OsStr, OsString};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Default,
    Env,
    Line(u8),
}

struct Matched {
    source: Option<Source>,
    values: Vec<OsString>,
}

impl Matched {
    fn set_source(&mut self, source: Source) {
        if let Some(existing) = self.source {
            self.source = Some(existing.max(source));
        } else {
            self.source = Some(source);
        }
    }

    fn holds(&self, wanted: &str) -> bool {
        let kept = OsString::from(wanted);
        self.values.iter().any(|v| OsString::as_os_str(v) == OsStr::new(&kept) && v == OsStr::new(wanted))
    }
}

struct Wrapped(OsString);

impl AsRef<OsStr> for Wrapped {
    fn as_ref(&self) -> &OsStr {
        &self.0
    }
}

fn main() {
    let w = Wrapped(OsString::from("inner"));
    println!("{}", OsStr::new(&w) == OsStr::new("inner"));
    let mut m = Matched { source: None, values: vec![OsString::from("world")] };
    for s in [Source::Env, Source::Default, Source::Line(2), Source::Line(1)] {
        m.set_source(s);
        println!("{:?}", m.source);
    }
    println!("{:?} {:?}", Source::Env.min(Source::Default), Source::Line(3).max(Source::Line(4)));
    println!("{} {}", m.holds("world"), m.holds("there"));
}
