// A `LazyLock` static of a struct that holds locks: every use reaches the same lock.
use std::sync::{LazyLock, Mutex, RwLock};

struct Tracked {
    inner: RwLock<Vec<u32>>,
    name: &'static str,
}

impl Tracked {
    fn add(&self, n: u32) {
        self.inner.write().unwrap().push(n);
    }
    fn sum(&self) -> u32 {
        self.inner.read().unwrap().iter().sum()
    }
}

struct Book {
    seen: Mutex<u32>,
}

impl Book {
    fn note(&self) -> u32 {
        let mut n = self.seen.lock().unwrap();
        *n += 1;
        *n
    }
}

static ROOMS: LazyLock<Tracked> = LazyLock::new(|| Tracked { inner: RwLock::new(vec![1]), name: "rooms" });
static BOOK: LazyLock<Book> = LazyLock::new(|| Book { seen: Mutex::new(0) });

pub fn run() -> String {
    ROOMS.add(2);
    ROOMS.add(3);
    let a = BOOK.note();
    let b = BOOK.note();
    let held = ROOMS.inner.read().unwrap().len();
    format!("{} {} {a} {b} {held}", ROOMS.name, ROOMS.sum())
}
