struct Total {
    seen: u32,
    sum: i64,
}

fn add(mut t: Total, x: i64) -> Total {
    t.seen += 1;
    t.sum += x;
    t
}

fn longer(best: usize, s: &String) -> usize {
    if s.len() > best { s.len() } else { best }
}

fn main() {
    let xs: Vec<f64> = vec![-3.5, f64::NAN, -1.25, -7.0];
    println!("{} {}", xs.iter().copied().fold(f64::NEG_INFINITY, f64::max), xs.iter().copied().fold(0.0, f64::min));
    let ys: Vec<f32> = vec![0.5, 2.5, 1.5];
    println!("{}", ys.into_iter().fold(0.0f32, f32::max));
    let ns: Vec<u64> = vec![4, 90, 7];
    println!("{} {}", ns.iter().copied().fold(10, u64::max), ns.iter().copied().fold(50, std::cmp::min));
    let t = (1..=4i64).fold(Total { seen: 0, sum: 0 }, add);
    println!("{} {}", t.seen, t.sum);
    let words = vec![String::from("a"), String::from("abc"), String::from("ab")];
    println!("{} {}", words.iter().fold(0, longer), words.len());
}
