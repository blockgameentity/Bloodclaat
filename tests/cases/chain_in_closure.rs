// An iterator chain held in a local is stepped or walked from inside another closure, whose body is
// not the one the chain's closures were written in.
fn stepped(v: &[u32]) -> u32 {
    let k = 10;
    let mut it = v.iter().map(|x| x * 2 + k);
    let first = it.next().unwrap_or(0);
    let second = Some(1u32).map(|n| n + it.next().unwrap_or(0)).unwrap_or(0);
    first * 1000 + second
}

fn walked(v: &[u32]) -> u32 {
    let k = 3;
    let it = v.iter().map(|x| x + k);
    Some(1u32).map(|n| n + it.sum::<u32>()).unwrap_or(0)
}

fn main() {
    let v = [1u32, 2, 3, 4];
    println!("{} {}", stepped(&v), walked(&v));
}
