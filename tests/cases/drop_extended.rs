//! Lists extended, and built, from chains that own values with drop work.
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn list(from: u32) -> Vec<Noisy> {
    (from..from + 3).map(Noisy).collect()
}

fn mapped(stop: bool) -> Result<usize, usize> {
    let mut out = vec![Noisy(1)];
    out.extend(list(10).into_iter().map(|n| Noisy(n.0 + 1)));
    println!("extended");
    if stop {
        return Err(out.len());
    }
    out.extend(list(20).into_iter().enumerate().map(|(i, n)| Noisy(n.0 + i as u32)));
    Ok(out.len())
}

fn filtered() {
    let mut out: Vec<Noisy> = Vec::new();
    out.extend(list(30).into_iter().filter_map(|n| if n.0 == 31 { None } else { Some(n) }));
    println!("filtered {}", out.len());
}

fn one(found: Option<u32>) -> Vec<Noisy> {
    found.map(Noisy).into_iter().collect()
}

pub fn run() -> String {
    let a = mapped(true);
    let b = mapped(false);
    filtered();
    let c = one(Some(40)).len();
    let d = one(None).len();
    format!("{a:?} {b:?} {c} {d}")
}
