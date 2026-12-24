// References to statics with atomics walked as a list written in place, alone or beside names.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Gauge {
    open: AtomicU64,
    closed: AtomicU64,
}

impl Gauge {
    const fn new() -> Gauge {
        Gauge { open: AtomicU64::new(0), closed: AtomicU64::new(0) }
    }
    fn close(&self) {
        self.closed.fetch_add(self.open.swap(0, Relaxed), Relaxed);
    }
}

static SLICES: Gauge = Gauge::new();
static BINDS: Gauge = Gauge::new();
static STATS: [Gauge; 2] = [Gauge::new(), Gauge::new()];

fn issued() {
    for gauge in [&SLICES, &BINDS] {
        gauge.close();
    }
}

fn told(site: usize) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    let st = &STATS[site];
    for (what, cell) in [("open", &st.open), ("closed", &st.closed), ("binds", &BINDS.closed)] {
        if what == "open" && site == 0 {
            continue;
        }
        out.push((format!("{site}.{what}"), cell.load(Relaxed)));
    }
    out
}

fn main() {
    SLICES.open.store(3, Relaxed);
    BINDS.open.store(4, Relaxed);
    STATS[1].open.store(5, Relaxed);
    issued();
    println!("{} {}", SLICES.closed.load(Relaxed), BINDS.closed.load(Relaxed));
    println!("{:?} {:?}", told(0), told(1));
}
