use crate::relax::{Relax, Spin};
use std::marker::PhantomData;

#[derive(Debug)]
pub struct Mutex<T, R = Spin> {
    data: T,
    relax: PhantomData<R>,
}

impl<T: Copy, R: Relax> Mutex<T, R> {
    pub fn new(data: T) -> Self {
        Mutex { data, relax: PhantomData }
    }

    pub fn get(&self) -> (T, u32) {
        (self.data, R::turns())
    }
}
