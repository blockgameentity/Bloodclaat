//! A latch that says how it waits by a parameter with a default, in a module that hands the name on.
mod mutex;
mod relax;
pub use relax::{Relax, Spin, Yield};
pub type Mutex<T> = crate::mutex::Mutex<T>;
pub use mutex::Mutex as Whole;
