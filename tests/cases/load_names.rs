//! Names and lines Blood reads differently: a function or constant named as a type, two closures
//! of one name, variants starting with `_` or lowercase, closures over tuple patterns.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
use std::collections::HashSet;

pub struct Yield {
    pub at: u32,
}
pub fn Yield(at: u32) -> Yield {
    Yield { at: at + 1 }
}
pub enum Lit {
    Int(u32),
}
pub fn Lit(n: u32) -> Lit {
    Lit::Int(n * 2)
}
pub struct Marker {
    pub ghost: u32,
}
pub const Marker: Marker = Marker { ghost: 3 };

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Plain,
    __Hidden,
    sRGB,
    _90,
}

fn twice(x: u32, flag: bool) -> u32 {
    if flag {
        let step = |k: u32| k + x;
        step(1)
    } else {
        let step = |k: u32| k * x;
        step(5)
    }
}

pub fn run() -> String {
    let mut out = String::new();
    out.push_str(&format!("{}\n", Op(2).run(3)));
    let y = Yield(4);
    let Lit::Int(n) = Lit(5);
    out.push_str(&format!("{} {} {}\n", y.at, n, Marker.ghost));
    out.push_str(&format!("{} {}\n", twice(3, true), twice(3, false)));
    for k in [Kind::Plain, Kind::__Hidden, Kind::sRGB, Kind::_90] {
        out.push_str(&format!("{k:?} "));
    }
    let pairs = [(1u32, 4u32), (5, 9), (10, 12)];
    let at = pairs.partition_point(|&(_, hi)| hi <= 9);
    let found = pairs.binary_search_by(|&(lo, hi)| {
        if lo <= 6 && 6 <= hi {
            std::cmp::Ordering::Equal
        } else if lo > 6 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    });
    let mut kept = vec![(1u32, 2u32), (3, 3), (4, 8)];
    kept.retain(|&(a, b)| a != b);
    out.push_str(&format!("\n{at} {found:?} {}\n", kept.len()));
    let mut seen = HashSet::new();
    for i in [1u32, 2, 1] {
        match i {
            1 => {
                seen.insert(i);
            }
            _ => drop(seen.insert(i + 10)),
        }
    }
    out.push_str(&format!("{}\n", seen.len()));
    out
}

pub struct Op(pub u32);
impl Op {
    pub fn run(&self, this: u32) -> u32 {
        self.0 + this
    }
}
