// A counted `Arc` named only in the header of an `impl` or in a trait's declaration.
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

struct Chunk {
    size: u32,
}

static FREED: AtomicU32 = AtomicU32::new(0);

impl Drop for Chunk {
    fn drop(&mut self) {
        FREED.fetch_add(self.size, Ordering::SeqCst);
    }
}

trait Mover<C> {
    fn retract(&self, chunk: &C) -> u32;
}

trait Keeper {
    fn keep(&self, chunk: Arc<Chunk>) -> Arc<Chunk>;
    fn twice(&self, chunk: &Arc<Chunk>) -> u32 {
        self.keep(chunk.clone()).size * 2
    }
}

struct Gate;

impl Mover<Arc<Chunk>> for Gate {
    fn retract(&self, chunk: &Arc<Chunk>) -> u32 {
        chunk.size + 1
    }
}

impl Keeper for Gate {
    fn keep(&self, chunk: Arc<Chunk>) -> Arc<Chunk> {
        chunk
    }
}

pub fn run() -> String {
    let mut out = String::new();
    {
        let c = Arc::new(Chunk { size: 7 });
        let d = c.clone();
        let a = Gate.retract(&c);
        drop(c);
        out += &format!("{} ", Gate.twice(&d));
        out += &format!("{a} {} {};", Gate.retract(&d), FREED.load(Ordering::SeqCst));
    }
    format!("{out} {}", FREED.load(Ordering::SeqCst))
}
