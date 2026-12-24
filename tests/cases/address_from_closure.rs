//! A closure lends a list to a struct that holds it as an address. Nothing keeps the list from
//! inside the closure, so it is said rather than read once Blood has freed it.
//@ gap: held by a closure or what is around it

struct Holder<'a> {
    list: &'a [u32],
    owned: Vec<u8>,
}

fn total(all: &[Holder]) -> u32 {
    all.iter().map(|h| h.list.iter().sum::<u32>() + h.owned.len() as u32).sum()
}

fn main() {
    let words: Vec<u32> = vec![3; 16];
    let build = || Holder { list: &words, owned: vec![1] };
    let all = vec![build()];
    println!("{}", total(&all));
}
