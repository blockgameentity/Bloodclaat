//! A `OnceLock` or `OnceCell` in a value, a local or a `static` is filled once and then read.
use std::cell::OnceCell;
use std::sync::{Arc, OnceLock};

struct Lazy {
    name: OnceLock<String>,
    size: OnceCell<u32>,
}

impl Lazy {
    fn name(&self, log: &mut Vec<u32>) -> String {
        self.name.get_or_init(|| {
            log.push(1);
            "first".to_string()
        })
        .clone()
    }
}

static LIMIT: OnceLock<u64> = OnceLock::new();

fn limit(v: u64) -> u64 {
    *LIMIT.get_or_init(|| v)
}

fn peek(cell: &OnceLock<u32>) -> Option<u32> {
    cell.get().copied()
}

pub fn run() -> String {
    let mut log = Vec::new();
    let l = Lazy { name: OnceLock::new(), size: OnceCell::new() };
    let a = l.name(&mut log);
    let b = l.name(&mut log);
    let empty = l.size.get().is_none();
    let stored = l.size.set(7).is_ok();
    let again = l.size.set(8);
    let shared = Arc::new(OnceLock::new());
    let other = Arc::clone(&shared);
    let before = peek(&shared);
    let _ = other.set(3u32);
    let early = LIMIT.get().is_none();
    let x = limit(10);
    let y = limit(20);
    let set = LIMIT.set(30);
    format!("{a} {b} {log:?} {empty} {stored} {again:?} {:?} {before:?} {:?} {early} {x} {y} {set:?}", l.size.get(), peek(&shared))
}
