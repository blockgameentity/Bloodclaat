//! A `dyn` with a hand-written `Debug`, in a crate of which only what is reached is translated.
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

pub trait Data: Send + Sync {
    fn event(&self) -> u32;
    fn debug(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Data")
    }
}

impl Debug for dyn Data {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.debug(f)
    }
}

#[derive(Debug)]
pub struct Proxy {
    pub id: u32,
    pub data: Option<Arc<dyn Data>>,
}

pub struct Numbered(pub u32);

impl Data for Numbered {
    fn event(&self) -> u32 {
        self.0
    }
    fn debug(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Numbered {}", self.0)
    }
}
