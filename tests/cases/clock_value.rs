//! `Instant::now` handed to a static cell as the function that fills it.
use std::sync::OnceLock;
use std::time::Instant;

fn elapsed_small() -> bool {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs() < 100
}

pub fn run() -> String {
    format!("{} {}", elapsed_small(), elapsed_small())
}
