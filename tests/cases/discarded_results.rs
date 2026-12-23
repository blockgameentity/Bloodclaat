//! A closure that answers nothing, ends on a call whose value is thrown away and returns early.

use std::sync::atomic::{AtomicU32, Ordering};

static HITS: AtomicU32 = AtomicU32::new(0);

fn bump(seen: &mut Vec<u32>, v: u32) -> u32 {
    seen.push(v);
    v
}

fn plain(seen: &mut Vec<u32>) {
    bump(seen, 40);
}

fn early(seen: &mut Vec<u32>, v: u32) {
    if v == 0 {
        return;
    }
    bump(seen, v);
}

fn branches(seen: &mut Vec<u32>, v: u32) {
    if v > 1 {
        bump(seen, v);
    } else {
        HITS.fetch_add(v, Ordering::SeqCst);
    }
}

pub fn run() -> String {
    let mut seen = Vec::new();
    plain(&mut seen);
    early(&mut seen, 0);
    early(&mut seen, 41);
    branches(&mut seen, 42);
    branches(&mut seen, 1);
    [1u32, 2, 3].iter().for_each(|&v| {
        if v == 2 {
            return;
        }
        HITS.fetch_add(v, Ordering::SeqCst);
    });
    let mut note = |v: u32| {
        if v == 0 {
            return;
        }
        bump(&mut seen, v);
    };
    note(0);
    note(7);
    let some: Option<()> = Some(5u32).map(|v| {
        if v == 0 {
            return;
        }
        HITS.fetch_add(v, Ordering::SeqCst);
    });
    let mut kept = vec![3u32, 1, 2];
    kept.retain(|&v| {
        if v == 1 {
            return false;
        }
        HITS.fetch_add(v, Ordering::SeqCst);
        true
    });
    format!("{} {seen:?} {some:?} {kept:?}", HITS.load(Ordering::SeqCst))
}
