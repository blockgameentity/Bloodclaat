// References to the atomics of a struct, given names in a list of pairs, chosen by an `if`, or not used.
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

const ZERO: AtomicU64 = AtomicU64::new(0);
pub struct Lanes { lanes: [AtomicU64; 4] }
impl Lanes {
    const fn new() -> Lanes { Lanes { lanes: [ZERO; 4] } }
    fn add(&self, n: u64) { self.lanes[(n % 4) as usize].fetch_add(n, Relaxed); }
    fn get(&self) -> u64 { self.lanes.iter().map(|l| l.load(Relaxed)).sum() }
}
struct Work { queued: AtomicU64, dropped: AtomicU64, waits: AtomicU64, wait_us: AtomicU64, lanes: Lanes }
static C: Work = Work { queued: ZERO, dropped: ZERO, waits: ZERO, wait_us: ZERO, lanes: Lanes::new() };
fn count(n: &AtomicU64, us: &AtomicU64, took: u64) { n.fetch_add(1, Relaxed); us.fetch_add(took, Relaxed); }
fn fields(out: &mut Vec<(String, u64)>) {
    let c = &C;
    for (name, v) in [("queued", &c.queued), ("dropped", &c.dropped), ("waits", &c.waits), ("wait_us", &c.wait_us)] {
        out.push((format!("prep.{name}"), v.load(Relaxed)));
    }
    out.push(("prep.lanes".to_owned(), c.lanes.get()));
}

#[derive(Default)]
struct Counts { before: AtomicU64, after: AtomicU64, on: AtomicBool }
static COUNTS: std::sync::LazyLock<Counts> = std::sync::LazyLock::new(Counts::default);
fn note(done: bool) -> bool {
    let class = if done { &COUNTS.after } else { &COUNTS.before };
    class.fetch_add(1, Relaxed);
    COUNTS.on.load(Relaxed)
}

#[derive(Default)]
struct Registry { stamp: AtomicU64, tables: Mutex<Vec<u32>> }
impl Registry {
    fn next(&self) -> u64 { let _ = &self.stamp; self.tables.lock().unwrap().push(1); self.tables.lock().unwrap().len() as u64 }
    fn pairs(&self) -> Vec<(&'static str, &AtomicU64)> { vec![("stamp", &self.stamp)] }
    fn total(&self, other: &Registry) -> u64 {
        let both = [("mine", &self.stamp), ("other", &other.stamp)];
        for (at, (name, one)) in both.iter().enumerate() { println!("{at} {name} {}", one.fetch_add(3, Relaxed)); }
        both.iter().map(|(_, one)| one.load(Relaxed)).sum()
    }
}

fn main() {
    count(&C.queued, &C.wait_us, 7);
    count(&C.waits, &C.wait_us, 5);
    C.dropped.store(9, Relaxed);
    C.lanes.add(6);
    let mut out = Vec::new();
    fields(&mut out);
    println!("{out:?}");
    COUNTS.on.store(true, Relaxed);
    println!("{} {}", note(true), note(false));
    note(true);
    println!("{} {}", COUNTS.after.load(Relaxed), COUNTS.before.load(Relaxed));
    let (a, b) = (Registry::default(), Registry::default());
    println!("{} {}", a.next(), a.next());
    b.stamp.store(4, Relaxed);
    println!("{}", a.total(&b));
    for (name, one) in a.pairs() { println!("{name} {}", one.load(Relaxed)); }
    println!("{} {}", a.stamp.load(Relaxed), b.stamp.load(Relaxed));
}
