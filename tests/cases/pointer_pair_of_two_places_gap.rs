//! A pair of raw pointers made of two places, from one of which is read and to the other written: here such a pair
//! keeps one place, so this is a gap.
//@ gap: a pair of pointers that may lead to two places
use std::marker::PhantomData;

struct InOut<'inp, 'out, T> {
    in_ptr: *const T,
    out_ptr: *mut T,
    _pd: PhantomData<(&'inp T, &'out mut T)>,
}

impl<'inp, 'out, T: Clone> InOut<'inp, 'out, T> {
    fn new(from: &'inp T, to: &'out mut T) -> Self {
        Self { in_ptr: from as *const T, out_ptr: to as *mut T, _pd: PhantomData }
    }
    fn copy(&mut self) {
        unsafe { *self.out_ptr = (*self.in_ptr).clone() }
    }
}

fn main() {
    let from = vec![1u8, 2, 3];
    let mut to = vec![0u8];
    InOut::new(&from, &mut to).copy();
    println!("{:?} {:?}", from, to);
}
