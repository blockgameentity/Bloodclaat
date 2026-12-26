//! `(&mut buf).take(3)`, a default that takes `self` by value and that the impl for `&mut T` leaves to
//! the trait: the answer holds the reference, and what is read through it moves the value on.
//@ gap: takes a reference by value
pub trait Buf {
    fn remaining(&self) -> usize;
    fn advance(&mut self, n: usize);
    fn take(self, limit: usize) -> Take<Self>
    where
        Self: Sized,
    {
        Take { inner: self, limit }
    }
}

pub struct Take<T> {
    inner: T,
    limit: usize,
}

impl<T: Buf> Take<T> {
    fn skip_all(&mut self) {
        let n = self.inner.remaining().min(self.limit);
        self.inner.advance(n);
    }
}

impl<T: Buf + ?Sized> Buf for &mut T {
    fn remaining(&self) -> usize {
        (**self).remaining()
    }
    fn advance(&mut self, n: usize) {
        (**self).advance(n)
    }
}

pub struct Count(usize);

impl Buf for Count {
    fn remaining(&self) -> usize {
        self.0
    }
    fn advance(&mut self, n: usize) {
        self.0 -= n;
    }
}

fn main() {
    let mut count = Count(7);
    (&mut count).take(3).skip_all();
    println!("{}", count.remaining());
}
