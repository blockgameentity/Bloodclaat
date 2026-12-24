//! `std::thread::Result` held in an enum: an alias of the standard library with one argument.
use std::sync::Arc;

struct Loud(Arc<str>);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

enum Hosted {
    Done(std::thread::Result<Result<Loud, String>>),
    Closed,
}

enum Plain {
    Done(std::thread::Result<u32>),
}

fn host(n: u32) -> Hosted {
    if n == 0 {
        return Hosted::Closed;
    }
    Hosted::Done(Ok(if n == 1 { Ok(Loud("one".into())) } else { Err(format!("no {n}")) }))
}

fn main() {
    let Plain::Done(joined) = Plain::Done(std::thread::spawn(|| 7).join());
    println!("{joined:?}");
    for n in 0..3 {
        match host(n) {
            Hosted::Done(Ok(Ok(v))) => println!("done {}", v.0),
            Hosted::Done(Ok(Err(e))) => println!("failed {e}"),
            Hosted::Done(Err(_)) => println!("panicked"),
            Hosted::Closed => println!("closed"),
        }
    }
    let kept = host(1);
    println!("kept {}", matches!(kept, Hosted::Done(_)));
    drop(kept);
    println!("end");
}
