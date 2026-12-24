//! A `RefCell` in a generic struct, whose own content is not of the parameter, and in a struct with
//! a derived `Default`.
use std::cell::RefCell;
use std::collections::BTreeSet;

#[derive(Default)]
struct Log {
    pages: Vec<u64>,
}

struct Registry<T> {
    tiles: Vec<T>,
    log: RefCell<Log>,
}

impl<T: Clone> Registry<T> {
    fn new() -> Registry<T> {
        Registry { tiles: Vec::new(), log: RefCell::default() }
    }

    fn insert(&mut self, tile: T, page: u64) {
        self.tiles.push(tile);
        self.log.borrow_mut().pages.push(page);
    }

    fn taken(&self) -> Vec<u64> {
        let Log { pages } = std::mem::take(&mut *self.log.borrow_mut());
        pages
    }
}

#[derive(Default)]
struct Refs {
    images: RefCell<BTreeSet<u64>>,
    views: RefCell<BTreeSet<u64>>,
    count: u32,
}

impl Refs {
    fn image(&self, raw: u64) {
        self.images.borrow_mut().insert(raw);
    }

    fn view(&self, raw: u64) {
        self.views.borrow_mut().insert(raw);
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut a: Registry<String> = Registry::new();
    let mut b: Registry<u32> = Registry::new();
    a.insert("x".to_string(), 1);
    a.insert("y".to_string(), 2);
    b.insert(7, 3);
    out += &format!("{:?} {:?} {:?}\n", a.taken(), b.taken(), a.taken());
    out += &format!("{} {}\n", a.tiles.len(), b.tiles.len());

    let refs = Refs::default();
    let other = Refs::default();
    refs.image(5);
    refs.image(4);
    refs.view(9);
    other.view(1);
    let mut wanted = refs.views.borrow().clone();
    wanted.extend(other.views.borrow().iter().copied());
    out += &format!("{:?} {:?} {}\n", refs.images.borrow(), wanted, refs.count);
    let lost: Vec<u64> = refs.images.borrow().iter().filter(|i| **i > 4).copied().collect();
    out += &format!("{lost:?} {}\n", other.images.borrow().is_empty());
    out
}
