// `(1..)` has no end: it is walked, never listed.
fn main() {
    let xs = [10u32, 20, 30];
    // The first side ends the walk, the second would not.
    let a: Vec<(u32, u32)> = xs.iter().copied().filter(|x| *x > 10).zip(1u32..).collect();
    println!("{a:?}");
    let b: Vec<u32> = std::iter::once(0u32).chain((1u32..).filter(|n| *n > 3).take(3)).collect();
    println!("{b:?}");
    let c: Vec<usize> = std::iter::once(7usize).chain(1usize..).take(4).collect();
    println!("{c:?}");
    let d: Vec<u32> = std::iter::once(0u32).chain((1u32..).take_while(|n| *n < 4)).collect();
    println!("{d:?}");
}
