//! Stands in for the crate of this name, which the translator knows: the items a program names, under
//! their names, and behaving as they do with one thread.
use std::ops::Deref;
use std::sync::{Arc, RwLock};

pub struct ArcSwapAny<T>(RwLock<T>);

pub type ArcSwap<T> = ArcSwapAny<Arc<T>>;

pub struct Guard<T>(T);

impl<T> Deref for Guard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> ArcSwapAny<Arc<T>> {
    pub fn from_pointee(value: T) -> Self {
        ArcSwapAny(RwLock::new(Arc::new(value)))
    }
}

impl<T: Clone> ArcSwapAny<T> {
    pub fn load(&self) -> Guard<T> {
        Guard(self.0.read().unwrap().clone())
    }

    pub fn load_full(&self) -> T {
        self.0.read().unwrap().clone()
    }

    pub fn store(&self, value: T) {
        *self.0.write().unwrap() = value;
    }
}
