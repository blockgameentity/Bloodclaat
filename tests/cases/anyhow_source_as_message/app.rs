//! An error with a source as a message: the crate ends the chain at it, the `dyn Error` enum would
//! follow its source.
//@ gap: taken: app::Wraps, which has a source, as the message of an anyhow::Error
//@ gap: absent: app::Wraps, which has a source, as the message of an anyhow::Error

use anyhow::{Context, Error};
use std::fmt;

#[derive(Debug)]
struct Wraps(std::fmt::Error);

impl fmt::Display for Wraps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("wraps")
    }
}

impl std::error::Error for Wraps {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

fn taken() -> String {
    Error::msg(Wraps(std::fmt::Error)).to_string()
}

fn absent() -> String {
    let none: Option<u32> = None;
    format!("{:#}", none.context(Wraps(std::fmt::Error)).unwrap_err())
}

pub fn run() -> String {
    taken() + &absent()
}
