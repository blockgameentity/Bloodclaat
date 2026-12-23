//! Named as the crate that re-exports std's descriptor types: rustc prints them by this way.
pub mod fd {
    pub use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
}
