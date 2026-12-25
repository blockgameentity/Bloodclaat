//! serde's `size_hint::cautious`: how much room to ask for, from a `size_of` Rust does not fix.

use std::{cmp, mem};

pub fn cautious<E>(hint: Option<usize>) -> usize {
    const MOST: usize = 1024 * 1024;
    if mem::size_of::<E>() == 0 {
        0
    } else {
        cmp::min(hint.unwrap_or(0), MOST / mem::size_of::<E>())
    }
}

pub fn gather<E: Clone>(items: &[E]) -> Vec<E> {
    let room = cautious::<E>(hint(items.len()));
    let mut out = Vec::with_capacity(room);
    out.extend_from_slice(items);
    out
}

fn hint(n: usize) -> Option<usize> {
    println!("hint {n}");
    Some(n)
}
