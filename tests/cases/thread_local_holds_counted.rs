// A thread-local `RefCell` of a struct that holds counted pointers to what changes: a batch of
// work kept per thread until it is taken out.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

// Deeper than a walk over the types goes.
struct A(B);
struct B(C);
struct C(D);
struct D(E);
struct E(F);
struct F(G);
struct G(H);
struct H(u32);

struct Timeline {
    table: A,
    value: AtomicU64,
    seen: Mutex<Vec<u64>>,
}

struct Pending {
    timeline: Arc<Timeline>,
    sets: u32,
    keep: Vec<String>,
}

struct Batch {
    depth: u32,
    items: Vec<Pending>,
}

thread_local! {
    static BATCH: RefCell<Batch> = const { RefCell::new(Batch { depth: 0, items: Vec::new() }) };
}

fn begin() {
    BATCH.with(|b| b.borrow_mut().depth += 1);
}

fn open() -> bool {
    BATCH.with(|b| b.borrow().depth > 0)
}

fn add(timeline: &Arc<Timeline>, sets: u32) {
    BATCH.with(|b| {
        let mut b = b.borrow_mut();
        b.items.push(Pending { timeline: timeline.clone(), sets, keep: vec![format!("kept {sets}")] });
    });
}

fn end() -> u32 {
    let items = BATCH.with(|b| {
        let mut b = b.borrow_mut();
        b.depth = b.depth.saturating_sub(1);
        std::mem::take(&mut b.items)
    });
    let mut total = 0;
    for item in items {
        item.timeline.value.fetch_add(u64::from(item.sets), Ordering::SeqCst);
        item.timeline.seen.lock().unwrap().push(u64::from(item.sets));
        println!("{}", item.keep.join(","));
        total += item.sets + item.timeline.table.0 .0 .0 .0 .0 .0 .0 .0;
    }
    total
}

fn main() {
    let timeline = Arc::new(Timeline { table: A(B(C(D(E(F(G(H(5)))))))), value: AtomicU64::new(0), seen: Mutex::new(Vec::new()) });
    begin();
    add(&timeline, 2);
    println!("{}", open());
    let theirs = timeline.clone();
    let other = thread::spawn(move || {
        println!("{}", open());
        begin();
        add(&theirs, 7);
        end()
    });
    println!("{}", other.join().unwrap());
    add(&timeline, 3);
    println!("{}", end());
    println!("{}", open());
    let seen = timeline.seen.lock().unwrap().clone();
    println!("{} {seen:?}", timeline.value.load(Ordering::SeqCst));
    println!("{}", Arc::strong_count(&timeline));
}
