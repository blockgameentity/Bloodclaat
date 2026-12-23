const GRANULE: u64 = 4;

fn granules(base: u64, len: u64) -> impl Iterator<Item = u64> {
    let first = base / GRANULE;
    let last = (base + len.max(1) - 1) / GRANULE;
    first..=last
}

struct Set { at: Vec<(u64, u64)> }
impl Set {
    fn spans(&self) -> impl Iterator<Item = u64> + '_ {
        self.at.iter().flat_map(|&(va, len)| (va / GRANULE..(va + len).div_ceil(GRANULE)).map(|g| g * GRANULE))
    }
}

fn odd(v: &[u32], k: u32) -> impl Iterator<Item = u32> + '_ { v.iter().copied().filter(move |x| x % k == 1) }

pub fn run() -> String {
    let base = 3u64;
    let mut seen = Vec::new();
    for n in granules(5, 9) { seen.push(n + base); }
    let s = Set { at: vec![(0, 9), (20, 4)] };
    let all: Vec<u64> = s.spans().collect();
    let first = 100u32;
    let v = [1u32, 2, 3, 4, 5];
    let picked: Vec<u32> = odd(&v, 2).map(|x| x + first).collect();
    let n = s.spans().filter(|&g| g > base).count();
    format!("{seen:?} {all:?} {picked:?} {n}")
}
