// Guards that hold a pointer to what they lend, shown as that, which is read from memory of no known layout: spin's.
//@ gap: std::UnsafeCell::new
//@ gap: call to core::ops::deref::DerefMut::deref_mut
use std::cell::UnsafeCell;
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Lock<T: ?Sized> {
    held: AtomicBool,
    data: UnsafeCell<T>,
}

pub struct Guard<'a, T: ?Sized + 'a> {
    held: &'a AtomicBool,
    data: *mut T,
}

impl<T> Lock<T> {
    pub const fn new(data: T) -> Self {
        Lock { held: AtomicBool::new(false), data: UnsafeCell::new(data) }
    }

    pub fn lock(&self) -> Guard<'_, T> {
        while self.held.swap(true, Ordering::Acquire) {}
        Guard { held: &self.held, data: self.data.get() }
    }
}

impl<T: ?Sized> Deref for Guard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*self.data }
    }
}

impl<T: ?Sized> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.data }
    }
}

impl<T: ?Sized> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        self.held.store(false, Ordering::Release);
    }
}

impl<T: ?Sized + fmt::Display> fmt::Display for Guard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(&**self, f)
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for Guard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

fn main() {
    let count = Lock::new(5u32);
    *count.lock() += 2;
    println!("{}", count.lock());
    println!("{:?}", count.lock());
    println!("{:>4}|", count.lock());
    let name = Lock::new(String::from("held"));
    name.lock().push('!');
    println!("{}", name.lock());
    println!("{:?}", name.lock());
}
