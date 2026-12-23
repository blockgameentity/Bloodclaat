//! `Option` and `Result` methods that only pass a value with drop work along.
struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn make(n: u32) -> Option<Loud> {
    if n > 0 {
        Some(Loud(n))
    } else {
        None
    }
}

fn need(n: u32) -> Result<Loud, u32> {
    let l = make(n).ok_or(7u32)?;
    println!("have {}", l.0);
    Ok(l)
}

fn lazy(n: u32) -> u32 {
    let l = make(n).unwrap_or_else(|| Loud(99));
    l.0
}

fn turn(n: u32) -> u32 {
    match need(n).map_err(|e| e + 1) {
        Ok(l) => l.0,
        Err(e) => e,
    }
}

pub fn run() -> String {
    let a = turn(1);
    println!("-");
    let b = turn(0);
    println!("-");
    let c = lazy(2);
    let d = lazy(0);
    let e = make(3).ok_or_else(|| 1u32).ok();
    println!("end");
    format!("{a} {b} {c} {d} {}\n", e.is_some())
}
