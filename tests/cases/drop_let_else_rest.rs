//! What `_` leaves in the pattern of a `let ... else` is dropped as the statement ends.

use std::sync::{Arc, Mutex};

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Entry {
    slot: Arc<Loud>,
}

static ALL: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

fn demote(all: &mut Vec<Entry>, n: usize) -> Option<(Entry, Vec<u64>)> {
    if n >= all.len() {
        return None;
    }
    let entry = all.remove(n);
    println!("took {}", entry.slot.0);
    Some((entry, vec![1, n as u64]))
}

fn both(n: u32) -> Result<(Loud, Loud, Loud), u32> {
    if n == 0 { Err(7) } else { Ok((Loud("first"), Loud("second"), Loud("third"))) }
}

fn sum(n: usize) -> u64 {
    let mut all = ALL.lock().unwrap();
    let Some((_, aliases)) = demote(&mut all, n) else { return 0 };
    println!("aliases {}", aliases.len());
    aliases.into_iter().sum()
}

fn middle(n: u32) -> Option<Loud> {
    let Ok((_, kept, _)) = both(n) else {
        println!("none");
        return None;
    };
    println!("kept {}", kept.0);
    if n == 2 {
        return None;
    }
    Some(kept)
}

fn whole(n: u32) -> u32 {
    for k in 0..3 {
        let Ok(_) = both(k * n) else { continue };
        println!("whole {k}");
        if k == 1 { break }
    }
    n
}

fn main() {
    ALL.lock().unwrap().push(Entry { slot: Arc::new(Loud("a")) });
    ALL.lock().unwrap().push(Entry { slot: Arc::new(Loud("b")) });
    println!("{}", sum(5));
    println!("{}", sum(1));
    println!("{}", sum(0));
    for n in 0..3 {
        let got = middle(n);
        println!("got {}", got.is_some());
    }
    println!("{}", whole(1));
}
