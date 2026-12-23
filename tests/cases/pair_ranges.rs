use std::collections::{BTreeMap, BTreeSet};

struct Vram { chunks: BTreeMap<(u32, u64), u64>, seen: BTreeSet<(u32, u64)> }

impl Vram {
    fn chunk_at(&self, backing: u32, offset: u64) -> Option<(u64, u64)> {
        let (&k, e) = self.chunks.range((backing, 0)..=(backing, offset)).next_back()?;
        Some((k.1, *e))
    }
    fn any(&self, backing: u32, start: u64, end: u64) -> bool {
        self.seen.range((backing, start)..(backing, end)).next().is_some()
    }
}

pub fn run() -> String {
    let mut v = Vram { chunks: BTreeMap::new(), seen: BTreeSet::new() };
    for (b, o) in [(1u32, 0u64), (1, 16), (2, 8), (1, 64)] {
        v.chunks.insert((b, o), o + b as u64);
        v.seen.insert((b, o));
    }
    format!("{:?} {:?} {:?} {} {}", v.chunk_at(1, 20), v.chunk_at(2, 7), v.chunk_at(2, 100), v.any(1, 1, 16), v.any(1, 1, 17))
}
