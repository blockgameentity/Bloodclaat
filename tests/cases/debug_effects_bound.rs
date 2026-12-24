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

fn id_of<P: Proxy>(proxy: &P) -> u32 {
    proxy.clone().id()
}

fn show<P: Proxy>(proxy: &P) {
    println!("{proxy:?} {:#?}", proxy.clone());
}

fn main() {
    let surface = Surface { number: 1, serial: Arc::new(AtomicU32::new(5)) };
    println!("{} {}", id_of(&surface), surface.serial.load(Ordering::Relaxed));
    println!("{surface:?}");
    show(&surface);
}
