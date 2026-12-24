use std::cell::Cell;
use std::collections::BTreeMap;

struct Rec {
    until: u64,
    seen: Cell<bool>,
}

struct Book {
    pages: BTreeMap<(u64, u64), Rec>,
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

    fn records(&self) -> Vec<((u64, u64), &Rec)> {
        self.pages.iter().map(|(&k, r)| (k, r)).collect()
    }

    fn late(&self, at: u64) -> Vec<(u64, u64)> {
        self.pages.iter().filter(|(_, r)| r.until > at).map(|(k, _)| *k).collect()
    }
}

struct Held<T> {
    tile: T,
}

struct Registry<T> {
    tiles: BTreeMap<(u64, u64), Held<T>>,
}

impl<T> Registry<T> {
    fn dead(&self, is_dead: &dyn Fn(&T) -> bool) -> Vec<(u64, u64)> {
        self.tiles.iter().filter_map(|(&k, e)| is_dead(&e.tile).then_some(k)).collect()
    }
}

fn main() {
    let mut book = Book { pages: BTreeMap::new() };
    let mut tiles = Registry { tiles: BTreeMap::new() };
    for k in 0..4 {
        book.pages.insert((k, 1), Rec { until: 10 - k, seen: Cell::new(false) });
        tiles.tiles.insert((k, 2), Held { tile: k });
    }
    println!("{} {}", book.next(), book.mark());
    for (k, r) in book.records() {
        println!("{k:?} {} {}", r.until, r.seen.get());
    }
    println!("{:?} {:?}", book.late(8), tiles.dead(&|t| *t % 2 == 1));
}
