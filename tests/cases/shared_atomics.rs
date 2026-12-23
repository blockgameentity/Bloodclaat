use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

struct Inner {
    hits: AtomicU64,
}

struct Stats {
    inner: Inner,
    open: AtomicBool,
    level: AtomicI32,
    small: AtomicU8,
    name: String,
}

struct Slot {
    used: AtomicUsize,
}

struct Table {
    slots: Vec<Slot>,
}

#[derive(Default)]
struct Counter {
    n: AtomicUsize,
    seen: AtomicBool,
}

#[derive(Default)]
struct Wrap {
    inner: Counter,
}

trait Object: Send + Sync {
    fn poke(&self) -> bool;
}

struct Sync1 {
    done: AtomicBool,
}

impl Object for Sync1 {
    fn poke(&self) -> bool {
        self.done.swap(true, Ordering::SeqCst)
    }
}

static TOTAL: AtomicU64 = AtomicU64::new(0);

fn fresh(name: &str) -> Stats {
    Stats {
        inner: Inner { hits: AtomicU64::new(0) },
        open: AtomicBool::new(true),
        level: AtomicI32::new(-3),
        small: AtomicU8::new(250),
        name: name.to_string(),
    }
}

impl Stats {
    // By hand: a new atomic with the value of the old one.
    fn copy(&self) -> Stats {
        Stats {
            inner: Inner { hits: AtomicU64::new(self.inner.hits.load(Ordering::Relaxed)) },
            open: AtomicBool::new(self.open.load(Ordering::Relaxed)),
            level: AtomicI32::new(self.level.load(Ordering::Relaxed)),
            small: AtomicU8::new(self.small.load(Ordering::Relaxed)),
            name: self.name.clone(),
        }
    }
    fn hit(&self) {
        self.inner.hits.fetch_add(1, Ordering::Relaxed);
    }
}

fn main() {
    let mut out = String::new();
    let shared = Arc::new(fresh("a"));
    let hs: Vec<_> = (0..8)
        .map(|_| {
            let s = shared.clone();
            std::thread::spawn(move || {
                for _ in 0..1000 {
                    s.hit();
                    s.level.fetch_sub(1, Ordering::SeqCst);
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    out += &format!("{} {} {}\n", shared.name, shared.inner.hits.load(Ordering::SeqCst), shared.level.load(Ordering::SeqCst));

    let copy = shared.copy();
    copy.hit();
    out += &format!("{} {}\n", copy.inner.hits.load(Ordering::SeqCst), shared.inner.hits.load(Ordering::SeqCst));

    out += &format!("{}\n", shared.open.swap(false, Ordering::AcqRel));
    out += &format!("{}\n", shared.open.load(Ordering::Acquire));
    let r = shared.open.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst);
    out += &format!("{r:?} {:?}\n", shared.open.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst));
    out += &format!("{} {}\n", shared.small.fetch_add(10, Ordering::SeqCst), shared.small.load(Ordering::SeqCst));
    shared.level.store(7, Ordering::Release);
    out += &format!("{}\n", shared.level.fetch_xor(5, Ordering::SeqCst) + shared.level.load(Ordering::SeqCst));

    let cell = Mutex::new(Vec::new());
    cell.lock().unwrap().push(Arc::new(fresh("b")));
    let taken = cell.lock().unwrap()[0].clone();
    taken.hit();
    out += &format!("{}\n", cell.lock().unwrap()[0].inner.hits.load(Ordering::SeqCst));
    cell.lock().unwrap()[0] = Arc::new(fresh("c"));
    taken.hit();
    out += &format!("{} {}\n", taken.inner.hits.load(Ordering::SeqCst), cell.lock().unwrap()[0].inner.hits.load(Ordering::SeqCst));

    let table = Arc::new(Table { slots: (0..3).map(|_| Slot { used: AtomicUsize::new(0) }).collect() });
    let also = table.clone();
    for i in 0..10 {
        also.slots[i % 3].used.fetch_add(i, Ordering::Relaxed);
    }
    for s in &table.slots {
        out += &format!("{} ", s.used.load(Ordering::Relaxed));
    }
    let c = Arc::new(Counter::default());
    let d = c.clone();
    d.n.fetch_add(4, Ordering::Relaxed);
    d.seen.fetch_or(true, Ordering::Relaxed);
    TOTAL.fetch_add(c.n.load(Ordering::Relaxed) as u64, Ordering::Relaxed);
    out += &format!("\n{} {} {}", c.n.load(Ordering::Relaxed), c.seen.load(Ordering::Relaxed), TOTAL.load(Ordering::Relaxed));

    let o: Arc<dyn Object> = Arc::new(Sync1 { done: AtomicBool::new(false) });
    let p = o.clone();
    out += &format!("\n{} {}", p.poke(), o.poke());

    let own = Counter { n: AtomicUsize::new(9), seen: AtomicBool::new(false) };
    out += &format!(" {}", own.n.into_inner());
    let w = Wrap::default();
    w.inner.n.fetch_add(2, Ordering::Relaxed);
    out += &format!(" {} {}", w.inner.n.load(Ordering::Relaxed), w.inner.seen.load(Ordering::Relaxed));
    out += &format!(" {}", shared.level.fetch_max(100, Ordering::SeqCst));
    out += &format!(" {}", shared.level.fetch_min(-9, Ordering::SeqCst));
    out += &format!(" {:?}", shared.level.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| Some(v * 3)));
    out += &format!(" {:?}", shared.level.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |_| None));
    out += &format!(" {}", shared.level.load(Ordering::SeqCst));
    println!("{out}");
}
