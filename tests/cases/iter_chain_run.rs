// A chain whose sides run code: each runs as its items are asked for, the first to its end first.
fn main() {
    let v = vec![1u32, 2, 3, 4];
    let w = vec![10u32, 20, 30];
    let noisy = |x: u32| {
        println!("run {x}");
        x
    };
    for x in v.iter().map(|x| noisy(*x)).chain(w.iter().copied()) {
        println!("got {x}");
        if x == 20 {
            break;
        }
    }
    let a: Vec<u32> = w.iter().copied().chain(v.iter().filter(|x| noisy(**x) > 2).copied()).collect();
    println!("{a:?}");
    let b: Vec<u32> = v.iter().map(|x| noisy(x * 2)).take_while(|x| *x < 5).chain([7, 8]).collect();
    println!("{b:?}");
    let c: u32 = v.iter().map(|x| noisy(*x)).chain(w.iter().map(|x| noisy(*x + 1))).chain(std::iter::once(9)).sum();
    println!("{c}");
    let found = v.iter().map(|x| noisy(x + 100)).chain(w.iter().map(|x| noisy(*x))).find(|x| *x > 101);
    println!("{found:?}");
    println!("{}", (0..3u32).map(|x| noisy(x)).chain(5..7).count());
    let taken: Vec<(usize, u32)> = v.iter().copied().chain(w.iter().map(|x| noisy(*x))).enumerate().skip(3).take(3).collect();
    println!("{taken:?}");
}
