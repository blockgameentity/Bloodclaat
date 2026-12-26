//! A lock with a parameter that has a default, re-exported at the root, as spin's.
pub mod mutex;
pub mod relax;
pub use mutex::Mutex;
