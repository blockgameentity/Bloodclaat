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

#[derive(Debug)]
struct Wrap<T> {
    held: T,
}

fn main() {
    let surface = Surface { number: 1, serial: Arc::new(AtomicU32::new(5)) };
    println!("{:?}", Wrap { held: surface.clone() });
}
