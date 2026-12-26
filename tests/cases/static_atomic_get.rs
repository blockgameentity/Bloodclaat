//! An element of an array of atomic statics asked for with `get`, of a whole array and of a row of
//! one, an index past the end, and the length of such an array.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

static SPANS: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
static WAIT_ON: [[AtomicU64; 3]; 2] = [const { [const { AtomicU64::new(0) }; 3] }; 2];
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn note_span(slot: usize, span: u32) {
    if let Some(cell) = SPANS.get(slot) {
        cell.fetch_max(span, Relaxed);
    }
}

fn waited(site: usize, holder: usize) -> bool {
    if let Some(cell) = WAIT_ON[site].get(holder) {
        cell.fetch_add(1, Relaxed);
        true
    } else {
        false
    }
}

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

fn main() {
    note_span(1, 7);
    note_span(1, 3);
    note_span(9, 9);
    println!("{} {} {}", waited(1, 2), waited(1, 3), waited(0, 0));
    println!("{} {}", SPANS[1].load(Relaxed), SPANS[3].load(Relaxed));
    println!("{} {} {}", WAIT_ON[1][2].load(Relaxed), WAIT_ON[0][0].load(Relaxed), WAIT_ON[1][0].load(Relaxed));
    last(5).store(6, Relaxed);
    println!("{} {} {}", LAST[2].load(Relaxed), last(2).load(Relaxed), LAST.len());
}
