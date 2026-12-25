fn backoff(attempt: u32) -> u64 {
    1u64 << attempt.saturating_sub(1).min(4)
}

fn pick(high: Option<u32>) -> u64 {
    let base = 3u64;
    base << match high {
        Some(n) => n.clamp(6, 20),
        None => 13u32,
    }
}

fn down(v: u64, a: u32, b: u32) -> u64 {
    v >> a.max(b)
}

fn main() {
    for a in 1..8 {
        print!("{} ", backoff(a));
    }
    println!();
    println!("{} {}", pick(Some(2)), pick(None));
    println!("{}", down(1 << 40, 3, 9));
}
