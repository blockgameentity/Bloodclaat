//! Stands for the `downcast_rs` crate, whose traits a `dyn` enum does not offer: this one has a
//! function without `self`, which would refuse the whole `dyn` otherwise.
pub trait Downcast {
    fn tag() -> u32
    where
        Self: Sized;
}
