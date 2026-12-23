//! Statics declared in methods of impl blocks and twice by one name in a function.
use std::sync::OnceLock;

pub struct Meter(pub u32);

impl Meter {
    pub fn base(&self) -> u32 {
        static BASE: OnceLock<u32> = OnceLock::new();
        *BASE.get_or_init(|| 10u32) + self.0
    }
}

fn twice(x: bool) -> u32 {
    if x {
        static SAID: OnceLock<u32> = OnceLock::new();
        *SAID.get_or_init(|| 1u32)
    } else {
        static SAID: OnceLock<u32> = OnceLock::new();
        *SAID.get_or_init(|| 2u32)
    }
}

pub fn run() -> String {
    format!("{} {} {}", Meter(5).base(), twice(true), twice(false))
}
