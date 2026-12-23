//! Standard types under shorter paths, as many crates offer them.
mod alias {
    pub use std::sync::Arc;
}
pub use alias::*;
pub mod fd {
    pub use std::os::fd::OwnedFd;
}
pub mod held {
    pub use std::sync::Mutex;
}
