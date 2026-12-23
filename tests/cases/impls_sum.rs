//! `Sum` and `Product` written by hand.
use std::iter::{Product, Sum};

struct Total(u32);

impl Sum for Total {
    fn sum<I: Iterator<Item = Total>>(iter: I) -> Self {
        Total(iter.map(|t| t.0).sum())
    }
}

impl Product for Total {
    fn product<I: Iterator<Item = Total>>(iter: I) -> Self {
        let mut all = 1;
        for t in iter {
            all *= t.0;
        }
        Total(all)
    }
}

fn main() {
    let a = vec![Total(2), Total(3), Total(4)];
    let b = vec![Total(5), Total(7)];
    println!("{} {}", Total::sum(a.into_iter()).0, Total::product(b.into_iter()).0);
}
