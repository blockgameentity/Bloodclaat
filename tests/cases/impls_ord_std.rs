//! `Ord` and `PartialOrd` called on std's own types.
use std::cmp::{self, Ordering};

fn name(o: Option<Ordering>) -> &'static str {
    match o {
        Some(Ordering::Less) => "less",
        Some(Ordering::Equal) => "equal",
        Some(Ordering::Greater) => "greater",
        None => "none",
    }
}

fn main() {
    let (a, b) = (3usize, 9usize);
    println!("{} {} {}", cmp::min(a, b), cmp::max(a, b), cmp::max(-4i32, -9));
    println!("{}", cmp::min('b', 'a'));
    let x = 1.5f64;
    let y = f64::NAN;
    println!("{} {} {}", name(x.partial_cmp(&2.0)), name(x.partial_cmp(&y)), name(2.0f32.partial_cmp(&2.0)));
    println!("{} {}", name(0.0f64.partial_cmp(&-0.0)), name(3.0f32.partial_cmp(&1.0)));
    let s = String::from("abc");
    println!("{} {}", name(s.as_str().partial_cmp("abd")), name(Some(s.cmp(&String::from("ab")))));
    let n: Option<u32> = None;
    println!("{} {}", name(Some(n.cmp(&Some(0)))), name(Some(2u32).partial_cmp(&Some(1))));
}
