use base::{Halve, Nanos, Time};

pub fn run() -> String {
    let t = Time(1549);
    format!("{} {}", t.nanos(), t.halved())
}
