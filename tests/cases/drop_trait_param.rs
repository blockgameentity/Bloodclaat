//! A method of a trait with a parameter that has drop work: each concrete impl owns what it is given.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Take<T> {
    fn take(&self, value: T, early: bool) -> Option<u32>;
}

struct Adds(u32);
struct Keeps(u32);

impl Take<Noisy> for Adds {
    fn take(&self, value: Noisy, early: bool) -> Option<u32> {
        if early {
            println!("early");
            return None;
        }
        let out = self.0 + value.0;
        println!("added {out}");
        Some(out)
    }
}

impl Take<Noisy> for Keeps {
    fn take(&self, value: Noisy, _early: bool) -> Option<u32> {
        let moved = value;
        println!("moved");
        Some(self.0 + moved.0)
    }
}

fn through<M: Take<Noisy>>(m: &M, n: u32, early: bool) -> Option<u32> {
    let got = m.take(Noisy(n), early)?;
    println!("through {got}");
    Some(got)
}

pub fn run() -> String {
    let a = through(&Adds(10), 1, false);
    let b = through(&Adds(10), 2, true);
    let c = through(&Keeps(20), 3, false);
    let d = Keeps(1).take(Noisy(4), false);
    format!("{a:?} {b:?} {c:?} {d:?}")
}
