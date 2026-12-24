use std::cell::Cell;
use std::collections::BTreeMap;

struct Rec {
    until: u64,
    seen: Cell<bool>,
}

struct Book {
    pages: BTreeMap<u64, Rec>,
}

impl Book {
    fn next(&self) -> u64 {
        self.pages.values().map(|r| r.until).min().unwrap_or(u64::MAX)
    }

    fn mark(&self) -> usize {
        for (_, r) in self.pages.iter() {
            r.seen.set(true);
        }
        self.pages.values().filter(|r| r.seen.get()).count()
    }

    fn records(&self) -> Vec<(u64, &Rec)> {
        self.pages.iter().map(|(&k, r)| (k, r)).collect()
    }
}

fn main() {
    let mut book = Book { pages: BTreeMap::new() };
    for k in 0..4 {
        book.pages.insert(k, Rec { until: 10 - k, seen: Cell::new(false) });
    }
    println!("{} {}", book.next(), book.mark());
    for (k, r) in book.records() {
        println!("{k} {} {}", r.until, r.seen.get());
    }
}
