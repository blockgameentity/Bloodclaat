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

fn main() {
    let surface = Surface { number: 1, serial: Arc::new(AtomicU32::new(5)) };
    assert_eq!(surface.number, 1, "{surface:?}");
    assert_ne!(surface.number, 2, "other: {:?}", surface);
    assert!(surface.number == 1, "held {surface:?}");
    println!("passed");
    let failed: Result<u32, Surface> = Err(surface.clone());
    assert!(surface.number == 1);
    println!("{}", failed.expect("surface"));
}
