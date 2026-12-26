//! `front_mut` of a deque over values with drop work: what is
//! written through the reference is what drops, once, where its owner ends.

use std::collections::VecDeque;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn front(all: &mut VecDeque<Loud>, to: u32) -> bool {
    let Some(first) = all.front_mut() else { return false };
    first.0 = to;
    true
}

fn main() {
    let mut all = VecDeque::new();
    println!("{}", front(&mut all, 1));
    all.push_back(Loud(1));
    all.push_back(Loud(2));
    all.push_back(Loud(3));
    println!("{}", front(&mut all, 10));
    all.push_front(Loud(9));
    println!("{}", front(&mut all, 91));
    println!("ends");
    drop(all);
    println!("last");
}
