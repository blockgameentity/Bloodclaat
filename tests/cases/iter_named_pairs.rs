//! A closure kept in a local, given the pairs of `enumerate` and `zip`.

struct Request {
    len: u32,
}

fn run(reads: &[Request], base: u32, early: bool) -> Vec<u32> {
    let run_one = |(idx, req): (usize, &Request)| {
        let at = idx as u32 + base;
        at * 100 + req.len
    };
    if early {
        reads.iter().enumerate().map(run_one).filter(|n| n % 2 == 0).collect()
    } else {
        reads.iter().enumerate().map(run_one).collect()
    }
}

fn main() {
    let reads = vec![Request { len: 3 }, Request { len: 4 }, Request { len: 8 }];
    println!("{:?} {:?}", run(&reads, 1, false), run(&reads, 2, true));
    let names = ["a", "b"];
    let counts = [5u32, 6];
    let label = |(name, n): (&&str, &u32)| format!("{name}{n}");
    let out: Vec<String> = names.iter().zip(&counts).map(label).collect();
    println!("{out:?}");
}
