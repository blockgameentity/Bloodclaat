// Iterator steps that are no closure literal: a local closure that takes the tuple of an
// `enumerate`, and `max` and `min` handed to `reduce` by name.
fn main() {
    let base = 10u64;
    let reads = vec![5u64, 6, 7];
    let run_one = |(i, r): (usize, &u64)| i as u64 * base + *r;
    let all: Vec<u64> = reads.iter().enumerate().map(run_one).collect();
    let masks = [3u32, 4, 5];
    let arg = |(n, &a): (usize, &u32)| (n as u32, a * 2);
    let pairs: Vec<(u32, u32)> = masks.iter().enumerate().map(arg).collect();
    let pcts = vec![1.5f64, 9.25, 3.0];
    let most = pcts.iter().map(|p| p * 2.0).reduce(f64::max);
    let least = pcts.iter().copied().reduce(f64::min);
    let sum: u64 = vec![1u64, 2, 3].into_iter().reduce(u64::max).unwrap();
    println!("{all:?} {pairs:?} {most:?} {least:?} {sum}");
}
