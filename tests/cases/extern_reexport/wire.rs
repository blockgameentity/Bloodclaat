pub extern crate bags;

pub fn filled(n: u32) -> bags::Bag {
    bags::Bag(vec![bags::Noisy(n), bags::Noisy(n + 1)])
}
