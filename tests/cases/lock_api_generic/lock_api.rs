//! A stand-in for `lock_api`: its `Mutex` is generic over the raw lock and the value.
pub mod mutex {
    use std::marker::PhantomData;
    use std::ops::{Deref, DerefMut};

    pub struct RawSpin;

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
