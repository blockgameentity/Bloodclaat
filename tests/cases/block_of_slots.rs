//! A boxed slice of structs of atomics made from one zeroed block of the allocator, kept in a static: its items are
//! read and written in place by several threads.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::*};

const WAYS: usize = 4;

#[repr(align(64))]
struct Slot {
    seq: AtomicU32,
    table: AtomicU64,
    frame: AtomicU64,
    tex: [AtomicU64; 16],
}

impl Slot {
    fn lock(&self) -> Option<u32> {
        let s = self.seq.load(Relaxed);
        (s & 1 == 0
            && self
                .seq
                .compare_exchange(s, s.wrapping_add(1), Acquire, Relaxed)
                .is_ok())
        .then_some(s)
    }

    fn unlock(&self, s: u32) {
        self.seq.store(s.wrapping_add(2), Release);
    }

    fn write(&self, table: u64, tex: &[u64]) {
        self.table.store(table, Relaxed);
        for (i, t) in tex.iter().enumerate() {
            self.tex[2 * i].store(*t, Relaxed);
            self.tex[2 * i + 1].store(*t << 1, Relaxed);
        }
    }
}

static SLOTS: OnceLock<Box<[Slot]>> = OnceLock::new();

fn slots() -> &'static [Slot] {
    SLOTS.get_or_init(|| zeroed_slots(1usize << 10))
}

fn zeroed_slots(n: usize) -> Box<[Slot]> {
    let layout = std::alloc::Layout::array::<Slot>(n).expect("slot array layout");
    unsafe {
        let p = std::alloc::alloc_zeroed(layout).cast::<Slot>();
        if p.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))
    }
}

fn base_of(table: u64) -> usize {
    (table as usize & (slots().len() / WAYS - 1)) * WAYS
}

fn put(table: u64) -> Option<usize> {
    let arr = slots();
    let base = base_of(table);
    for way in 0..WAYS {
        let i = base + way;
        let s = &arr[i];
        if s.table.load(Relaxed) != 0 {
            continue;
        }
        if let Some(k) = s.lock() {
            let free = s.table.load(Relaxed) == 0;
            if free {
                s.write(table, &[table * 3, table * 5]);
            }
            s.unlock(k);
            if free {
                return Some(i);
            }
        }
    }
    None
}

fn get(table: u64) -> Option<(u64, u64)> {
    let base = base_of(table);
    for way in 0..WAYS {
        let s = &slots()[base + way];
        if s.table.load(Acquire) == table {
            return Some((s.tex[0].load(Relaxed), s.tex[3].load(Relaxed)));
        }
    }
    None
}

fn main() {
    println!(
        "{} slots, all empty: {}",
        slots().len(),
        slots().iter().all(|s| s.table.load(Relaxed) == 0)
    );
    println!(
        "aligned: {}",
        (&slots()[1] as *const Slot as usize) % 64 == 0
    );
    let workers: Vec<_> = (0..4u64)
        .map(|t| {
            std::thread::spawn(move || {
                // Each thread has sets of its own.
                (1..200u64)
                    .filter(|n| n % 4 == t)
                    .filter(|n| put(*n).is_some())
                    .count()
            })
        })
        .collect();
    let placed: usize = workers.into_iter().map(|w| w.join().unwrap()).sum();
    println!("placed {placed}");
    println!("{:?} {:?} {:?}", get(7), get(198), get(999));
    println!("{:?} {:?}", put(7 + 256), get(7 + 256));
    let mut used = 0;
    for s in slots() {
        if let Some(k) = s.lock() {
            if s.table.load(Relaxed) != 0 {
                used += 1;
                s.table.store(0, Relaxed);
            }
            s.frame.fetch_add(1, Relaxed);
            s.unlock(k);
        }
    }
    println!("{used} were used, {:?} now", get(7));
    println!(
        "{}",
        slots()[1023].seq.load(Relaxed) + slots()[1023].frame.load(Relaxed) as u32
    );
    let _ = std::io::Write::flush(&mut std::io::stdout());
    println!("{}", slots()[slots().len()].seq.load(Relaxed));
}
