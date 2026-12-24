//! A borrow of a `Vec` where a slice is wanted, walked, kept, chosen between, and guards over lengths.
use std::collections::HashMap;

struct Ph { v: u32, args: Vec<u32> }

struct Defs<'a> { phis: HashMap<u32, &'a [u32]> }

impl<'a> Defs<'a> {
    fn sum(&self, v: u32) -> u32 {
        let mut s = 0;
        if let Some(args) = self.phis.get(&v) {
            for &a in *args {
                s += a;
            }
        }
        if let Some(args) = self.phis.get(&v) {
            for a in args.iter() {
                s += a * 10;
            }
        }
        s
    }
}

fn kept(phis: &[Ph]) -> Defs<'_> {
    let mut d = Defs { phis: HashMap::new() };
    for ph in phis {
        d.phis.insert(ph.v, &ph.args);
    }
    d
}

fn second(guards: &[Vec<Option<u8>>], b: usize, at: usize) -> Option<u8> {
    guards.get(b).and_then(|g| g.get(at)).copied().flatten()
}

fn pick(succs: &[Vec<usize>], v: usize, one: &[usize; 1]) -> usize {
    let ps = if succs[v].is_empty() { &one[..] } else { &succs[v] };
    ps.iter().sum()
}

fn walk(maybe: Option<&Vec<u32>>) -> u32 {
    let mut s = 0;
    if let Some(elems) = maybe {
        for e in elems {
            s += e;
        }
    }
    s
}

fn guarded(v: u32, list: &[Vec<u32>], i: usize) -> u32 {
    match v {
        _ if list[i].is_empty() => 1,
        _ if list[i].len() == 1 => 2,
        _ => 4,
    }
}

pub fn run() -> String {
    let phis = vec![Ph { v: 1, args: vec![2, 3] }, Ph { v: 2, args: vec![] }];
    let d = kept(&phis);
    let guards = vec![vec![Some(7), None], vec![]];
    let succs = vec![vec![], vec![4, 5]];
    let e = vec![1, 2, 3];
    let lists = vec![vec![], vec![1], vec![1, 2]];
    format!(
        "{} {} {:?} {:?} {:?} {} {} {} {} {} {} {}",
        d.sum(1),
        d.sum(9),
        second(&guards, 0, 0),
        second(&guards, 0, 1),
        second(&guards, 5, 0),
        pick(&succs, 0, &[9]),
        pick(&succs, 1, &[9]),
        walk(Some(&e)),
        guarded(3, &lists, 0),
        guarded(3, &lists, 1),
        guarded(3, &lists, 2),
        guarded(5, &lists, 2),
    )
}
