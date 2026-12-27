//! A module with one of its own in a folder.
pub mod steps;

pub fn far(n: u32) -> u32 {
    steps::of(n).iter().sum()
}
