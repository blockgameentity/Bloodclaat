//! `Drop` of a generic struct that calls its parameter's trait method, which has effects: it is
//! copied for the one type the struct is made with.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

trait Doomed {
    fn raw(&self) -> u32;
    fn destroy(&self);
}

struct Pipeline {
    handle: u32,
    gone: Arc<AtomicU32>,
}

impl Doomed for Pipeline {
    fn raw(&self) -> u32 {
        self.handle
    }
    fn destroy(&self) {
        self.gone.fetch_add(self.handle, Ordering::SeqCst);
    }
}

struct Doom<P: Doomed>(Arc<P>);

impl<P: Doomed> Drop for Doom<P> {
    fn drop(&mut self) {
        println!("dooming {}", self.0.raw());
        self.0.destroy();
    }
}

fn replaced<P: Doomed>(fast: &Arc<P>) {
    let doom = Doom(Arc::clone(fast));
    println!("{}", doom.0.raw());
}

fn main() {
    let gone = Arc::new(AtomicU32::new(0));
    let fast = Arc::new(Pipeline { handle: 7, gone: gone.clone() });
    replaced(&fast);
    println!("{}", gone.load(Ordering::SeqCst));
    let held = Doom(fast);
    println!("{}", gone.load(Ordering::SeqCst));
    drop(held);
    println!("{}", gone.load(Ordering::SeqCst));
}
