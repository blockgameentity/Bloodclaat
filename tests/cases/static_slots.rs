//! A lock or a once-filled list that is a `static` is one slot, made on first use.
use std::fmt::Write;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock, RwLock};

static SEEN: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static NAMES: RwLock<Vec<String>> = RwLock::new(Vec::new());
static TABLE: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
static MADE: AtomicU32 = AtomicU32::new(0);
static SLOW: OnceLock<u32> = OnceLock::new();
static LATE: LazyLock<u32> = LazyLock::new(|| slowly(7));

fn slowly(n: u32) -> u32 {
    std::thread::sleep(std::time::Duration::from_millis(20));
    MADE.fetch_add(1, Ordering::SeqCst);
    n
}

fn raced() -> u32 {
    for n in 0..4 {
        assert!(*SLOW.get_or_init(|| slowly(n + 1)) > 0 && *LATE == 7);
    }
    MADE.load(Ordering::SeqCst)
}

fn note(n: u32) -> usize {
    let mut seen = SEEN.lock().unwrap();
    seen.push(n);
    seen.len()
}

fn table() -> &'static Mutex<Vec<String>> {
    TABLE.get_or_init(|| Mutex::new(vec!["start".to_string()]))
}

pub fn run() -> String {
    let mut out = String::new();
    for n in [4, 2, 9] {
        writeln!(out, "{}", note(n)).unwrap();
        NAMES.write().unwrap().push(n.to_string());
        table().lock().unwrap().push(n.to_string());
    }
    writeln!(out, "{:?}", *SEEN.lock().unwrap()).unwrap();
    writeln!(out, "{}", NAMES.read().unwrap().len()).unwrap();
    let names = table().lock().unwrap();
    writeln!(out, "{:?}", *names).unwrap();
    writeln!(out, "{:?} {} {}", raced(), SLOW.set(100).is_err(), *LATE).unwrap();
    out
}
