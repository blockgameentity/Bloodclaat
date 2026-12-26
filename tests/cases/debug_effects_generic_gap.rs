//@ gap: which needs effects
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

trait Proxy: std::fmt::Debug + Clone {
    fn id(&self) -> u32;
}

#[derive(Debug, Clone)]
struct Surface {
    number: u32,
    serial: Arc<AtomicU32>,
}

impl Proxy for Surface {
    fn id(&self) -> u32 {
        self.number
    }
}

// Written out for a `Surface`, it would never end.
#[derive(Debug)]
struct Chain<T> {
    held: T,
    next: Option<Box<Chain<T>>>,
}

fn main() {
    let surface = Surface { number: 1, serial: Arc::new(AtomicU32::new(5)) };
    println!("{:?}", Chain { held: surface.clone(), next: None });
}
