// Values leaked once and reached through `&'static` from a map in one `static` and a slot in another.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

struct Waiter {
    woken: Mutex<u64>,
    paired: AtomicUsize,
}

static MADE: OnceLock<Mutex<HashMap<usize, &'static Waiter>>> = OnceLock::new();
static LAST: Mutex<Option<&'static Waiter>> = Mutex::new(None);

fn waiter(key: usize) -> &'static Waiter {
    let table = MADE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut table = table.lock().unwrap();
    if let Some(&w) = table.get(&key) {
        return w;
    }
    let w: &'static Waiter = Box::leak(Box::new(Waiter {
        woken: Mutex::new(0),
        paired: AtomicUsize::new(key),
    }));
    table.insert(key, w);
    w
}

pub fn run() -> String {
    let a = waiter(1);
    *a.woken.lock().unwrap() += 2;
    a.paired.fetch_add(10, Ordering::Relaxed);
    *LAST.lock().unwrap() = Some(a);
    let b = waiter(1);
    let other = waiter(2);
    let last = LAST.lock().unwrap().map(|w| *w.woken.lock().unwrap());
    let woken = *b.woken.lock().unwrap();
    let paired = b.paired.load(Ordering::Relaxed);
    let fresh = other.paired.load(Ordering::Relaxed);
    format!("{woken} {paired} {fresh} {last:?}")
}
