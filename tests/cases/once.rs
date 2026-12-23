//! `static` `Once`s run their closure the first time only, early returns included.
use std::sync::Once;
use std::sync::atomic::{AtomicU32, Ordering};

static INIT: Once = Once::new();
static SKIP: Once = Once::new();
static RUNS: AtomicU32 = AtomicU32::new(0);

fn setup(log: &mut Vec<u32>, v: u32) {
    INIT.call_once(|| {
        RUNS.fetch_add(v, Ordering::Relaxed);
        log.push(v);
    });
}

fn early(v: u32) {
    SKIP.call_once(|| {
        if v > 3 {
            return;
        }
        let _ = RUNS.fetch_add(100, Ordering::Relaxed);
    });
}

pub fn run() -> String {
    let mut log = Vec::new();
    let before = INIT.is_completed();
    setup(&mut log, 2);
    setup(&mut log, 5);
    early(9);
    early(1);
    format!("{before} {} {} {log:?} {}", INIT.is_completed(), RUNS.load(Ordering::Relaxed), SKIP.is_completed())
}
