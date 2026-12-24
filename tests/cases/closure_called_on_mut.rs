fn main() {
    let mut x = 1u32;
    let mut v = vec![1u32];
    let f = |n: &mut u32| *n += 1;
    f(&mut x);
    f(&mut v[0]);
    (|n: &mut u32| *n += 5)(&mut x);
    println!("{x} {v:?}");
}
