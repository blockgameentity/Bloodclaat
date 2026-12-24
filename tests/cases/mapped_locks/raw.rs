//! A dependency with a raw lock of its own, as `dashmap` has: the translator's lock replaces it, and
//! its impl of `lock_api`'s trait is left out.
pub struct Spin;

impl lock_api::RawRwLock for Spin {
    fn lock_shared(&self) -> usize {
        lock_api::untranslatable(&1)
    }
}

pub fn version() -> u32 {
    4
}
