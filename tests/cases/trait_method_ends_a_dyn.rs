//! A trait method that needs an effect only because it ends a `Box<dyn Trait>`, as `update_secrets` of rustls'
//! `KernelState` does with the expander its key schedule takes.
use std::sync::atomic::{AtomicU32, Ordering};

static ENDED: AtomicU32 = AtomicU32::new(0);

trait Expander {
    fn expand(&self, by: u32) -> u32;
}

struct Keyed(u32);
struct Plain;

impl Expander for Keyed {
    fn expand(&self, by: u32) -> u32 {
        self.0 * by
    }
}

impl Drop for Keyed {
    fn drop(&mut self) {
        ENDED.fetch_add(self.0, Ordering::Relaxed);
    }
}

impl Expander for Plain {
    fn expand(&self, by: u32) -> u32 {
        by
    }
}

fn taken(from: Box<dyn Expander>, by: u32) -> u32 {
    from.expand(by)
}

trait State {
    fn update(&mut self, with: Box<dyn Expander>) -> Result<u32, String>;
}

struct Traffic {
    secret: u32,
}

struct Quic;

impl State for Traffic {
    fn update(&mut self, with: Box<dyn Expander>) -> Result<u32, String> {
        self.secret = taken(with, self.secret);
        Ok(self.secret)
    }
}

impl State for Quic {
    fn update(&mut self, _with: Box<dyn Expander>) -> Result<u32, String> {
        Err("not supported".to_string())
    }
}

struct Connection {
    state: Box<dyn State>,
}

impl Connection {
    fn update(&mut self, with: Box<dyn Expander>) -> Result<u32, String> {
        self.state.update(with)
    }
}

fn main() {
    let states: Vec<Box<dyn State>> = vec![Box::new(Traffic { secret: 5 }), Box::new(Quic)];
    for state in states {
        let mut c = Connection { state };
        println!("{:?}", c.update(Box::new(Keyed(3))));
        println!("{:?}", c.update(Box::new(Plain)));
        println!("{}", ENDED.load(Ordering::Relaxed));
    }
}
