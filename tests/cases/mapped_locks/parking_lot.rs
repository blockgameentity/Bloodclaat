//! A stand-in for `parking_lot`: its locks are aliases of `lock_api`'s, and none of it is translated.
pub use lock_api;

pub struct RawMutex {
    held: std::sync::atomic::AtomicBool,
}

unsafe impl lock_api::RawMutex for RawMutex {
    const INIT: RawMutex = RawMutex { held: std::sync::atomic::AtomicBool::new(false) };

    fn lock(&self) {
        while !self.try_lock() {
            std::thread::yield_now();
        }
    }

    fn try_lock(&self) -> bool {
        !self.held.swap(true, std::sync::atomic::Ordering::Acquire)
    }

    unsafe fn unlock(&self) {
        self.held.store(false, std::sync::atomic::Ordering::Release);
    }
}

pub struct RawRwLock;

pub type Mutex<T> = lock_api::Mutex<RawMutex, T>;
pub type MutexGuard<'a, T> = lock_api::MutexGuard<'a, RawMutex, T>;
pub type RwLock<T> = lock_api::RwLock<RawRwLock, T>;
pub type RwLockReadGuard<'a, T> = lock_api::RwLockReadGuard<'a, RawRwLock, T>;
pub type RwLockWriteGuard<'a, T> = lock_api::RwLockWriteGuard<'a, RawRwLock, T>;
