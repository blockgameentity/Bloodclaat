//! A `&mut` got from behind a guard in a block of its own: the value goes back as that block ends,
//! before the guard of the block around it is released.
use std::collections::BTreeMap;
use std::sync::Mutex;

static SHARD: Mutex<Option<BTreeMap<u64, u64>>> = Mutex::new(None);

fn note(slot: u64, target: u64) -> bool {
    let mut kept = false;
    {
        let mut guard = SHARD.lock().unwrap();
        if target == 0 {
            if let Some(shard) = guard.as_mut() {
                kept = shard.remove(&slot).is_some();
            }
        } else {
            let shard = guard.get_or_insert_with(|| BTreeMap::new());
            match shard.get(&slot).copied() {
                Some(old) if old == target => kept = true,
                None if shard.len() >= 2 => {
                    shard.insert(99, slot);
                    return false;
                }
                _ => {
                    shard.insert(slot, target);
                }
            }
        }
    }
    kept
}

fn many() -> usize {
    let mut guard = SHARD.lock().unwrap();
    for n in 0..3 {
        let shard = guard.get_or_insert_with(|| BTreeMap::new());
        shard.insert(200 + n, n);
    }
    guard.as_ref().map_or(0, |m| m.len())
}

fn ended_inside(slot: u64) -> u64 {
    let mut seen = 0;
    {
        let mut guard = SHARD.lock().unwrap();
        let shard = guard.get_or_insert_with(|| BTreeMap::new());
        shard.insert(slot, 1);
        seen += shard.len() as u64;
    }
    let last = {
        let mut guard = SHARD.lock().unwrap();
        let shard = guard.get_or_insert_with(|| BTreeMap::new());
        shard.insert(slot + 1, 1);
        *shard.keys().next_back().unwrap()
    };
    seen += last;
    seen
}

pub fn run() -> String {
    let steps = [note(1, 0), note(1, 5), note(1, 5), note(2, 6), note(3, 7), note(1, 0), note(1, 0)];
    let n = many();
    let inside = ended_inside(400);
    let held = SHARD.lock().unwrap();
    format!("{steps:?} {n} {inside} {:?}", held.as_ref().unwrap())
}
