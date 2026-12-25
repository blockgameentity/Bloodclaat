//! Lazy chains kept in a local and stepped: a `peekable` filter and map that is merged with a
//! sorted list, as victory-devmem's `apply_flips`, and a `flat_map` asked for its first two.

struct Block {
    insts: Vec<usize>,
}

fn merge(flips: &[(u64, bool)], kept: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    let mut out: Vec<(u64, u64)> = Vec::new();
    let mut sets = flips.iter().filter(|&&(_, on)| on).map(|&(va, _)| (va, va + 4)).peekable();
    let mut kept = kept.into_iter().peekable();
    loop {
        let next = match (kept.peek(), sets.peek()) {
            (Some(&k), Some(&s)) => if k.0 <= s.0 { kept.next() } else { sets.next() },
            (Some(_), None) => kept.next(),
            (None, Some(_)) => sets.next(),
            (None, None) => break,
        };
        let (lo, hi) = next.expect("peeked");
        match out.last_mut() {
            Some(last) if lo <= last.1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

fn unique(blocks: &[Block], offset: usize) -> Option<(usize, usize)> {
    let mut at = blocks
        .iter()
        .enumerate()
        .flat_map(|(b, block)| block.insts.iter().enumerate().map(move |(i, inst)| (b, i, inst)))
        .filter(|(_, _, inst)| **inst == offset)
        .map(|(b, i, _)| (b, i));
    let first = at.next()?;
    at.next().is_none().then_some(first)
}

fn main() {
    println!("{:?}", merge(&[(2, true), (9, false), (20, true)], vec![(0, 3), (30, 40)]));
    let blocks = [Block { insts: vec![1, 2] }, Block { insts: vec![3, 2] }];
    println!("{:?} {:?} {:?}", unique(&blocks, 3), unique(&blocks, 2), unique(&blocks, 7));
}
