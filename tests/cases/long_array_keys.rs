//! Arrays of bytes as the keys of a `HashMap` and a `HashSet`, as the hash parts of store paths
//! are looked up, in a struct that derives `Debug` over one of them.

use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct Heads {
    by_part: HashMap<[u8; 32], usize>,
}

fn part(of: u8) -> [u8; 32] {
    let mut out = [b'0'; 32];
    out[31] = of;
    out
}

fn main() {
    let mut heads = Heads { by_part: HashMap::with_capacity(4) };
    let mut again = Vec::new();
    for (index, of) in [b'a', b'b', b'a', b'c'].into_iter().enumerate() {
        again.push(heads.by_part.insert(part(of), index));
    }
    println!("{again:?} {}", heads.by_part.len());
    let wanted = part(b'a');
    println!("{:?} {:?}", heads.by_part.get(&wanted).copied(), heads.by_part.get(&part(b'z')));
    println!("{}", heads.by_part.contains_key(&part(b'b')));
    if let Some(at) = heads.by_part.get_mut(&part(b'b')) {
        *at += 100;
    }
    *heads.by_part.entry(part(b'd')).or_insert(0) += 7;
    println!("{:?} {:?}", heads.by_part.remove(&part(b'b')), heads.by_part.get(&part(b'd')));
    let mut all: Vec<(u8, usize)> = Vec::new();
    for (key, at) in &heads.by_part {
        all.push((key[31], *at));
    }
    all.sort();
    println!("{all:?}");

    let mut seen: HashSet<[u8; 16]> = HashSet::new();
    println!("{} {}", seen.insert([1; 16]), seen.insert([1; 16]));
    println!("{} {}", seen.contains(&[1; 16]), seen.contains(&[2; 16]));
    println!("{} {}", seen.remove(&[1; 16]), seen.len());
    let mut small: HashMap<[u8; 2], u32> = HashMap::new();
    small.insert([3, 4], 5);
    println!("{:?} {small:?}", small.get(&[3, 4]));
}
