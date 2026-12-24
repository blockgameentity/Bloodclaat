//@ gap: iterator held as a value whose closures capture a closure parameter
// Blood keeps no closure parameter in the object's struct.
fn two(mut x: impl Iterator<Item = u32>) -> u32 {
    x.next().unwrap_or(0) * 10 + x.next().unwrap_or(0)
}

fn kept(all: &[u32], keep: impl Fn(u32) -> bool) -> u32 {
    two(all.iter().copied().filter(|x| keep(*x)))
}

fn main() {
    println!("{}", kept(&[1, 2, 3, 4], |n| n > 1));
}
