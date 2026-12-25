//! `Option::map` and `Result::map` of `Box::new`: the value moves into the box and ends with it.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn made(n: u32) -> Result<Noisy, u32> {
    if n == 0 { Err(n) } else { Ok(Noisy(n)) }
}

fn boxed(n: u32) -> Option<Box<Noisy>> {
    made(n).map_err(|_| println!("refused")).ok().map(Box::new)
}

fn main() {
    for n in [0, 5] {
        let got = boxed(n);
        println!("{}", got.is_some());
    }
    let other: Result<Box<Noisy>, u32> = made(6).map(Box::new);
    println!("{}", other.is_ok());
    println!("end");
}
