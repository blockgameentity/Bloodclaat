//! A generic function that ends only values of concrete types hands its parameter on all the same,
//! so it may be given a type with drop work.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn check(fail: bool) -> Result<(), ()> {
    if fail { Err(()) } else { Ok(()) }
}

fn keep<T>(out: &mut Vec<T>, value: T, id: u32, fail: bool) -> Result<(), ()> {
    out.push(value);
    let own = Loud { id };
    check(fail)?;
    println!("past {}", own.id);
    Ok(())
}

pub fn run() -> String {
    let mut out = Vec::new();
    let a = keep(&mut out, Loud { id: 1 }, 10, false).is_ok();
    let b = keep(&mut out, Loud { id: 2 }, 20, true).is_ok();
    println!("held");
    format!("{a} {b} {}\n", out.len())
}
