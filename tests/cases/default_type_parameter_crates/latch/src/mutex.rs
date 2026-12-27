use crate::{Relax, Spin};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Mutex<T, R = Spin> {
    held: AtomicBool,
    pub value: T,
    relax: PhantomData<R>,
}

impl<T, R> Mutex<T, R> {
    pub fn new(value: T) -> Self {
        Mutex { held: AtomicBool::new(false), value, relax: PhantomData }
    }
}

impl<T, R: Relax> Mutex<T, R> {
    pub fn take(&self) -> u32 {
        if self.held.swap(true, Ordering::SeqCst) {
            R::relax()
        } else {
            0
        }
    }
}
