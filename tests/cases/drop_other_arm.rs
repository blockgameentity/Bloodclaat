//! What a bare `_` arm leaves of a temporary, where the arm returns or panics, is dropped on the
//! way out, in Rust's order.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

enum Kind {
    Concat(Vec<Noisy>),
    Other(Noisy),
}

fn kind(n: u32) -> Kind {
    if n == 0 {
        Kind::Concat(vec![Noisy("c")])
    } else {
        Kind::Other(Noisy("o"))
    }
}

fn split(n: u32) -> Result<usize, String> {
    let _outer = Noisy("outer");
    let parts = match kind(n) {
        Kind::Concat(xs) => xs,
        _ => return Err("not a concat".to_string()),
    };
    println!("parts {}", parts.len());
    Ok(parts.len())
}

fn main() {
    for n in 0..2 {
        match split(n) {
            Ok(v) => println!("ok {v}"),
            Err(e) => println!("err {e}"),
        }
    }
}
