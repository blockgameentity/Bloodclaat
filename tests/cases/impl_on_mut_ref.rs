//! A trait implemented for `&mut` a struct that has no impl of its own, as serde_json's
//! `Deserializer`: called by value on the reference, on the struct behind one, and through a bound.
trait Take {
    type Error: std::fmt::Display;
    fn take<T: Into<u64> + Copy>(self, add: T) -> Result<u64, Self::Error>;
}

struct Source {
    left: u64,
}

impl<'a> Take for &'a mut Source {
    type Error = String;
    fn take<T: Into<u64> + Copy>(self, add: T) -> Result<u64, String> {
        if self.left == 0 {
            return Err("empty".to_string());
        }
        self.left -= 1;
        Ok(self.left + add.into())
    }
}

fn twice<S: Take>(s: S) -> Result<u64, S::Error> {
    s.take(100u32)
}

fn main() {
    let mut source = Source { left: 2 };
    for _ in 0..3 {
        match twice(&mut source) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("error: {e}"),
        }
    }
    let mut other = Source { left: 1 };
    let r = &mut other;
    println!("{:?}", r.take(5u8).map_err(|e| e.len()));
    println!("{:?} {}", (&mut other).take(7u16).map_err(|e| e.len()), other.left);
}
