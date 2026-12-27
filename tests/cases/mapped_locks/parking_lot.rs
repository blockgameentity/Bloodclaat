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

pub use condvar::Condvar;

pub mod condvar {
    pub struct Condvar {
        own: std::sync::Condvar,
    }

    impl Condvar {
        pub const fn new() -> Condvar {
            Condvar { own: std::sync::Condvar::new() }
        }

        pub fn wait<T>(&self, guard: &mut crate::MutexGuard<'_, T>) {
            lock_api::MutexGuard::given(guard, |held| self.own.wait(held).unwrap());
        }

        pub fn notify_one(&self) -> bool {
            self.own.notify_one();
            true
        }

        pub fn notify_all(&self) -> usize {
            self.own.notify_all();
            0
        }
    }
}

pub type Mutex<T> = lock_api::Mutex<RawMutex, T>;
pub type MutexGuard<'a, T> = lock_api::MutexGuard<'a, RawMutex, T>;
pub type RwLock<T> = lock_api::RwLock<RawRwLock, T>;
pub type RwLockReadGuard<'a, T> = lock_api::RwLockReadGuard<'a, RawRwLock, T>;
pub type RwLockWriteGuard<'a, T> = lock_api::RwLockWriteGuard<'a, RawRwLock, T>;
