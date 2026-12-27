// The one type that implements a trait seen as `dyn` holds such a `dyn` itself, as hyper-util's `Timer`: no value of
// it can be made, and Blood refuses an enum that is only made of itself.
use std::sync::Arc;

trait Timer {
    fn after(&self, by: u64) -> u64;
    fn reset(&mut self, to: u64);
}

struct Shared(Arc<dyn Timer + Send + Sync>);

impl Timer for Shared {
    fn after(&self, by: u64) -> u64 {
        self.0.after(by) + 1
    }
    fn reset(&mut self, to: u64) {
        println!("reset to {to}");
    }
}

struct Conf {
    timer: Option<Arc<dyn Timer + Send + Sync>>,
    base: u64,
}

impl Conf {
    fn wrapped(&self) -> Option<Shared> {
        self.timer.as_ref().map(|t| Shared(t.clone()))
    }
    fn deadline(&self, by: u64) -> u64 {
        match &self.timer {
            Some(t) => t.after(by),
            None => self.base + by,
        }
    }
}

fn main() {
    let conf = Conf { timer: None, base: 40 };
    println!("{} {}", conf.deadline(2), conf.wrapped().is_none());
}
