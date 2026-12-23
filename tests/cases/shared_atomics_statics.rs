//! A static that only leads to a struct with atomics, as through an `Arc` or a `OnceLock`, leaves
//! the struct's copies sharing them.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

struct Line {
    name: String,
    next: AtomicU64,
}

struct Window {
    line: Line,
}

struct Pool {
    made: AtomicU64,
}

static LAST: Mutex<Option<Arc<Line>>> = Mutex::new(None);
static WINDOW: OnceLock<Option<Window>> = OnceLock::new();
static POOLS: Mutex<Vec<Arc<Pool>>> = Mutex::new(Vec::new());

fn take(line: &Line) -> u64 {
    line.next.fetch_add(1, Relaxed)
}

fn window(times: u64) -> (String, u64) {
    match WINDOW.get_or_init(|| Some(Window { line: Line { name: "w".to_string(), next: AtomicU64::new(5) } })) {
        Some(w) => {
            for _ in 0..times {
                take(&w.line);
            }
            (w.line.name.clone(), w.line.next.load(Relaxed))
        }
        None => (String::new(), 0),
    }
}

fn main() {
    let line = Arc::new(Line { name: "a".to_string(), next: AtomicU64::new(0) });
    *LAST.lock().unwrap() = Some(line.clone());
    take(&line);
    window(2);
    let pool = Arc::new(Pool { made: AtomicU64::new(0) });
    POOLS.lock().unwrap().push(pool.clone());
    for p in POOLS.lock().unwrap().iter() {
        p.made.fetch_add(3, Relaxed);
    }
    let held = LAST.lock().unwrap().clone();
    if let Some(l) = held {
        println!("{} {}", l.name, take(&l));
    }
    let (name, next) = window(0);
    println!("{name} {next}");
    println!("{} {}", line.next.load(Relaxed), pool.made.load(Relaxed));
}
