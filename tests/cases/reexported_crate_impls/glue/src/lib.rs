//! A crate that hands on the crate under it by another name, as `glib` does `gobject_sys`.

pub use raw_sys as ffi;

pub trait FromPtr<P: Copy> {
    /// # Safety
    /// `p` is only looked at as an address.
    unsafe fn from_ptr(p: P) -> Self;
}

#[macro_export]
macro_rules! object {
    ($name:ident) => {
        impl $crate::FromPtr<*mut $crate::ffi::Thing> for $name {
            unsafe fn from_ptr(p: *mut $crate::ffi::Thing) -> Self {
                println!("mut");
                $name(p as usize as u32)
            }
        }
    };
}
