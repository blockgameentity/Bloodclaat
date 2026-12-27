//! Boxed slices of `repr(C)` structs taken from memory and kept by statics: one made by a function
//! with branches that is named, one by a closure; gone over whole and in parts.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[repr(C)]
struct Pair {
    hits: AtomicU32,
    weight: AtomicU32,
}

static SMALL: OnceLock<Box<[Pair]>> = OnceLock::new();
static BY_NAME: OnceLock<Box<[Pair]>> = OnceLock::new();

struct Table {
    name: &'static str,
    pairs: &'static [Pair],
}

fn empty(n: usize) -> Box<[Pair]> {
    let layout = std::alloc::Layout::array::<Pair>(n).unwrap();
    unsafe {
        let p = std::alloc::alloc_zeroed(layout) as *mut Pair;
        Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))
    }
}

fn six() -> Box<[Pair]> {
    if std::env::args().count() > 100 {
        return empty(100);
    }
    empty(6)
}

impl Table {
    fn hit(&self, i: usize) -> u32 {
        self.pairs[i].hits.fetch_add(1, Relaxed) + 1
    }

    fn all(&self) -> &[Pair] {
        self.pairs
    }
}

fn total(pairs: &[Pair]) -> u32 {
    pairs
        .iter()
        .map(|p| p.hits.load(Relaxed) * p.weight.load(Relaxed))
        .sum()
}

fn main() {
    let t = Table {
        name: "pairs",
        pairs: BY_NAME.get_or_init(six),
    };
    println!("{} {} {}", t.name, t.pairs.len(), t.pairs.is_empty());
    for (i, p) in t.all().iter().enumerate() {
        p.weight.store(i as u32 + 1, Relaxed);
    }
    for i in [0, 3, 3, 5] {
        println!("{i}: {}", t.hit(i));
    }
    println!("{} of which {}", total(t.all()), total(&t.all()[1..4]));
    println!(
        "{}",
        t.pairs.iter().filter(|p| p.hits.load(Relaxed) > 0).count()
    );
    let small = SMALL.get_or_init(|| empty(3));
    small[2].hits.store(4, Relaxed);
    small[2].weight.store(5, Relaxed);
    println!("{} {}", small.len(), total(small));
}
