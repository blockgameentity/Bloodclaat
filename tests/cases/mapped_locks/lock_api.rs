//! A stand-in for `lock_api`: the translator has its own locks, so none of this is translated. What
//! `Raw` does, Blood could not say, and a gap in a translated item would fail the case.
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

/// Never called.
pub fn untranslatable(x: &u32) -> usize {
    let p = x as *const u32;
    let n: usize;
    unsafe { std::arch::asm!("mov {0}, {1}", out(reg) n, in(reg) p) };
    n
}

pub mod mutex {
    use super::*;

    pub struct Mutex<R, T> {
        raw: PhantomData<R>,
        data: std::sync::Mutex<T>,
    }

    pub struct MutexGuard<'a, R, T> {
        raw: PhantomData<R>,
        held: std::sync::MutexGuard<'a, T>,
    }

    impl<R, T> Mutex<R, T> {
        pub fn new(value: T) -> Self {
            Mutex { raw: PhantomData, data: std::sync::Mutex::new(value) }
        }

        pub fn lock(&self) -> MutexGuard<'_, R, T> {
            MutexGuard { raw: PhantomData, held: self.data.lock().unwrap() }
        }
    }

    impl<'a, R, T> Deref for MutexGuard<'a, R, T> {
        type Target = T;
        fn deref(&self) -> &T {
            &self.held
        }
    }

    impl<'a, R, T> DerefMut for MutexGuard<'a, R, T> {
        fn deref_mut(&mut self) -> &mut T {
            &mut self.held
        }
    }
}

pub mod rwlock {
    use super::*;

    pub struct RwLock<R, T> {
        raw: PhantomData<R>,
        data: std::sync::RwLock<T>,
    }

    pub struct RwLockReadGuard<'a, R, T> {
        raw: PhantomData<R>,
        held: std::sync::RwLockReadGuard<'a, T>,
    }

    pub struct RwLockWriteGuard<'a, R, T> {
        raw: PhantomData<R>,
        held: std::sync::RwLockWriteGuard<'a, T>,
    }

    impl<R, T> RwLock<R, T> {
        pub fn new(value: T) -> Self {
            RwLock { raw: PhantomData, data: std::sync::RwLock::new(value) }
        }

        pub fn read(&self) -> RwLockReadGuard<'_, R, T> {
            RwLockReadGuard { raw: PhantomData, held: self.data.read().unwrap() }
        }

        pub fn write(&self) -> RwLockWriteGuard<'_, R, T> {
            RwLockWriteGuard { raw: PhantomData, held: self.data.write().unwrap() }
        }
    }

    impl<'a, R, T> Deref for RwLockReadGuard<'a, R, T> {
        type Target = T;
        fn deref(&self) -> &T {
            &self.held
        }
    }

    impl<'a, R, T> Deref for RwLockWriteGuard<'a, R, T> {
        type Target = T;
        fn deref(&self) -> &T {
            &self.held
        }
    }

    impl<'a, R, T> DerefMut for RwLockWriteGuard<'a, R, T> {
        fn deref_mut(&mut self) -> &mut T {
            &mut self.held
        }
    }
}

pub use mutex::{Mutex, MutexGuard};
pub use rwlock::{RwLock, RwLockReadGuard, RwLockWriteGuard};
