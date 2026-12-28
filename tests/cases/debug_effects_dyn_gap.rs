//@ gap: which needs effects
// A `&dyn Debug` that is kept shows what the value is then, not what it was when it was taken.
use std::fmt::Debug;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone)]
struct Surface { number: u32, serial: Arc<AtomicU32> }

struct Kept<'a> { what: &'a dyn Debug }
impl<'a> Kept<'a> { fn new(what: &'a dyn Debug) -> Self { Kept { what } } }

fn main() {
    let surface = Surface { number: 1, serial: Arc::new(AtomicU32::new(5)) };
    let kept = Kept::new(&surface);
    surface.serial.store(6, Ordering::SeqCst);
    println!("{:?} {}", kept.what, surface.number);
}
