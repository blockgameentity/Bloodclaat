struct Seen { hits: [u64; 4], last: u64 }

fn set(total: &mut u64, seen: &mut Option<&mut Seen>, at: usize, v: u64) {
    *total += v;
    if let Some(s) = seen {
        s.hits[at] = v;
        s.last = at as u64;
    }
}

fn step(total: &mut u64, seen: &mut Option<&mut Seen>, n: usize) {
    for at in 0..n {
        set(total, seen, at, at as u64 + 10);
    }
}

fn walk(n: usize, mut seen: Option<&mut Seen>) -> u64 {
    let mut total = 0;
    step(&mut total, &mut seen, n);
    set(&mut total, &mut seen, 3, 99);
    total
}

fn main() {
    let mut s = Seen { hits: [0; 4], last: 0 };
    let t = walk(3, Some(&mut s));
    println!("{t} {:?} {}", s.hits, s.last);
    println!("{}", walk(2, None));
    let mut other = Seen { hits: [1; 4], last: 7 };
    walk(1, Some(&mut other));
    println!("{:?} {}", other.hits, other.last);
}
