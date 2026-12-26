// A crate's stream over a type of the caller's choice, as anstream's `AutoStream`, written through
// `Box<dyn Write>` alone: the locked writer is an associated type, the stream is asked as `&dyn` whether
// it strips, and the stripping goes on over writes.
//@ gap-beside: implementation of IsWide for
//@ gap-beside: implementation of RawStream for
//@ gap-beside: implementation of Sealed for
//@ gap-beside: Strip.strip_next: a struct that holds
use std::io::Write;
use stream::Auto;

fn open(strip: Option<bool>) -> Box<dyn Write> {
    let lock = std::io::stdout().lock();
    match strip {
        Some(strip) => Box::new(Auto::with(lock, strip)),
        None => Box::new(Auto::new(lock)),
    }
}

pub fn run() -> String {
    let mut n = 0;
    for strip in [None, Some(false), Some(true)] {
        let mut out = open(strip);
        out.write_all(b"one <red>two</red> three <bl").unwrap();
        out.write_all(b"ue>four</blue>\n").unwrap();
        n += out.write(b"five<x>\n").unwrap();
        out.flush().unwrap();
    }
    format!("{n}")
}
