//@ gap: RawBorrow
// The place of an element worked out from two addresses: no numbers of the two could say it.
struct Part { name: String, n: u32 }
fn index(all: &[Part], one: &Part) -> usize {
    let at = one as *const Part as usize;
    let first = &all[0] as *const Part as usize;
    (at - first) / std::mem::size_of::<Part>()
}
fn main() {
    let all = vec![Part { name: "a".into(), n: 1 }, Part { name: "b".into(), n: 2 }];
    println!("{} {}", index(&all, &all[1]), all[1].name.len() + all[0].n as usize);
}
