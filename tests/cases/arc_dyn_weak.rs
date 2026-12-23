use std::sync::{Arc, Weak};

trait Greet: Send + Sync {
    fn greet(&self) -> u64;
}

struct Plain {
    n: u64,
}

impl Greet for Plain {
    fn greet(&self) -> u64 {
        self.n
    }
}

struct Keep {
    held: Weak<dyn Greet>,
}

impl Keep {
    fn ask(&self) -> u64 {
        match self.held.upgrade() {
            Some(g) => g.greet(),
            None => 0,
        }
    }
}

fn main() {
    let a: Arc<dyn Greet> = Arc::new(Plain { n: 4 });
    let keep = Keep { held: Arc::downgrade(&a) };
    let b = a.clone();
    println!("{} {}", keep.ask(), b.greet());
    drop(a);
    println!("{}", keep.ask());
    drop(b);
    println!("{}", keep.ask());
}
