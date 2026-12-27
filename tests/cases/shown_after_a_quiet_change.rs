//! What an earlier argument of a formatting macro changes without a `&mut` is seen by a later one that is shown.
use std::cell::{Cell, OnceCell, RefCell};
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

static SEEN: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static NEAR: Cell<u32> = const { Cell::new(0) };
}

/// Shown as the set of what it holds, so by lines of its own.
struct Own {
    count: Cell<u32>,
    items: RefCell<Vec<u32>>,
    whole: AtomicU32,
    locked: Mutex<u32>,
    once: OnceCell<u32>,
}

impl fmt::Debug for Own {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let items = self.items.borrow();
        let all = [self.count.get(), self.whole.load(Ordering::SeqCst), *self.locked.lock().unwrap(), self.once.get().copied().unwrap_or(0)];
        f.debug_set().entries(items.iter()).entries(all.iter()).finish()
    }
}

impl Own {
    fn new() -> Own {
        Own { count: Cell::new(0), items: RefCell::new(vec![]), whole: AtomicU32::new(0), locked: Mutex::new(0), once: OnceCell::new() }
    }

    fn bump(&self) -> u32 {
        self.count.set(self.count.get() + 1);
        self.count.get()
    }

    fn push(&self, x: u32) -> usize {
        self.items.borrow_mut().push(x);
        self.items.borrow().len()
    }

    fn more(&self) -> u32 {
        self.whole.fetch_add(1, Ordering::SeqCst)
    }

    fn lock(&self) -> u32 {
        let mut held = self.locked.lock().unwrap();
        *held += 5;
        *held
    }

    fn fill(&self) -> u32 {
        *self.once.get_or_init(|| 9)
    }

    /// Changes nothing.
    fn total(&self) -> usize {
        self.items.borrow().len()
    }
}

/// Shows what is not in it.
struct Outside;

impl fmt::Debug for Outside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries([SEEN.load(Ordering::SeqCst), NEAR.with(|n| n.get())].iter()).finish()
    }
}

fn seen() -> u32 {
    SEEN.fetch_add(1, Ordering::SeqCst) + 1
}

fn near() -> u32 {
    NEAR.with(|n| {
        n.set(n.get() + 1);
        n.get()
    })
}

fn deeper() -> u32 {
    seen() + near()
}

fn main() {
    let x = Own::new();
    println!("{} {:?}", x.bump(), x);
    println!("{} {:?}", x.push(7), x);
    println!("{} {:?}", x.more(), x);
    println!("{} {:?}", x.lock(), x);
    println!("{} {:?}", x.fill(), x);
    println!("{} {:?}", x.total(), x);
    println!("{} {:?}", x.count.replace(20), x);
    println!("{} {:?}", x.whole.swap(30, Ordering::SeqCst), x);

    let o = Outside;
    println!("{} {:?}", seen(), o);
    println!("{} {:?}", near(), o);
    println!("{} {:?}", deeper(), o);
    let step = || seen() + 100;
    println!("{} {:?}", step(), o);
    let text = format!("{:?} {} {:?}", o, SEEN.fetch_add(1, Ordering::SeqCst), o);
    println!("{text}");
}
