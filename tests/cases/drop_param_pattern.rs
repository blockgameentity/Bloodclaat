//! Parameters written as patterns, over values with drop work: what a pattern binds ends before what
//! it leaves.
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Job {
    at: u32,
    held: Noisy,
}

fn triples(from: u32) -> Vec<(Noisy, Noisy, Noisy)> {
    (0..2).map(|i| (Noisy(from + i * 10), Noisy(from + i * 10 + 1), Noisy(from + i * 10 + 2))).collect()
}

fn last() -> Vec<Noisy> {
    triples(100).into_iter().map(|(_, _, job)| job).collect()
}

fn first() -> u32 {
    triples(200).into_iter().map(|(job, _, _)| job.0).map(|n| n + 1).collect::<Vec<u32>>().iter().sum()
}

fn both((a, b): (Noisy, Noisy), Job { at, held }: Job, stop: bool) -> Result<u32, u32> {
    println!("in {} {} {at}", a.0, b.0);
    if stop {
        return Err(held.0);
    }
    Ok(a.0 + held.0)
}

fn some((_, kept): (Noisy, u32)) -> u32 {
    println!("in some");
    kept
}

pub fn run() -> String {
    let jobs = last();
    println!("kept {}", jobs.len());
    let n = first();
    let a = both((Noisy(1), Noisy(2)), Job { at: 3, held: Noisy(4) }, true);
    let b = both((Noisy(5), Noisy(6)), Job { at: 7, held: Noisy(8) }, false);
    let c = some((Noisy(9), 10));
    format!("{n} {a:?} {b:?} {c}")
}
