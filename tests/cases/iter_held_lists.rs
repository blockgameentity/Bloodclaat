// std iterators kept in fields and handed to functions, which are a list and a position.
use std::collections::{btree_map, hash_map, BTreeMap, HashMap};

struct A<'a> {
    it: btree_map::Iter<'a, u32, u32>,
}
impl<'a> Iterator for A<'a> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.it.next().map(|(k, v)| k + v)
    }
}

struct B {
    it: btree_map::IntoIter<u32, u32>,
}
impl Iterator for B {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.it.next().map(|(k, v)| k + v)
    }
}

struct C<'a> {
    it: hash_map::Keys<'a, u32, u32>,
}
impl<'a> C<'a> {
    fn one(&mut self) -> Option<u32> {
        self.it.next().copied()
    }
}

struct D<'a> {
    it: std::iter::Enumerate<std::slice::Iter<'a, u32>>,
}
impl<'a> D<'a> {
    fn one(&mut self) -> Option<u32> {
        self.it.next().map(|(i, x)| i as u32 + x)
    }
}


struct F<'a> {
    it: std::iter::Peekable<std::slice::Iter<'a, u32>>,
}
impl<'a> F<'a> {
    fn one(&mut self) -> Option<u32> {
        let x = self.it.peek().map(|x| **x)?;
        self.it.next();
        Some(x)
    }
}

struct G<'a> {
    values: btree_map::Values<'a, u32, u32>,
    parts: std::str::Split<'a, char>,
    lines: std::str::Lines<'a>,
}
impl<'a> G<'a> {
    fn one(&mut self) -> String {
        format!("{:?} {:?} {:?}", self.values.next(), self.parts.next(), self.lines.next())
    }
}

fn words(f: &mut std::str::SplitWhitespace) -> u32 {
    f.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)
}

fn main() {
    let m: BTreeMap<u32, u32> = [(1, 2), (3, 4)].into_iter().collect();
    let v = vec![5u32, 6, 7];
    let mut a = A { it: m.iter() };
    println!("{:?} {:?}", a.next(), a.next());
    let b = B { it: m.clone().into_iter() };
    println!("{:?}", b.collect::<Vec<_>>());
    let h: HashMap<u32, u32> = [(9, 1)].into_iter().collect();
    let mut c = C { it: h.keys() };
    println!("{:?} {:?}", c.one(), c.one());
    let mut d = D { it: v.iter().enumerate() };
    println!("{:?} {:?}", d.one(), d.one());
    let mut f = F { it: v.iter().peekable() };
    println!("{:?} {:?}", f.one(), f.one());
    let mut w = "1 2 3".split_whitespace();
    println!("{} {}", words(&mut w), words(&mut w));
    let mut g = G { values: m.values(), parts: "a,b".split(','), lines: "x\ny".lines() };
    println!("{} {} {}", g.one(), g.one(), g.one());
}
