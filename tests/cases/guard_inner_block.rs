//! A `&mut` taken from behind a guard in an inner block is stored back as that block ends, and the
//! guard is released by the block around it.
use std::sync::Mutex;

#[derive(Default)]
struct Shard {
    items: Vec<u32>,
    dropped: u32,
}

static SHARD: Mutex<Option<Shard>> = Mutex::new(None);

fn note(n: u32) -> bool {
    let mut added = false;
    {
        let mut guard = SHARD.lock().unwrap();
        if n == 0 {
            if let Some(shard) = guard.as_mut() {
                shard.items.clear();
            }
        } else {
            let shard = guard.get_or_insert_with(Shard::default);
            if shard.items.len() >= 3 {
                shard.dropped += 1;
                return false;
            }
            shard.items.push(n);
            added = true;
        }
    }
    added
}

fn show() {
    let guard = SHARD.lock().unwrap();
    match guard.as_ref() {
        Some(s) => println!("{:?} dropped {}", s.items, s.dropped),
        None => println!("none"),
    }
}

fn main() {
    for n in [0, 1, 2, 3, 4, 5, 0, 6] {
        let added = note(n);
        print!("{n} {added} ");
        show();
    }
}
