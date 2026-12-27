use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

struct List<T> {
    items: Vec<T>,
    notified: usize,
}

struct Shared<T> {
    notified: AtomicUsize,
    list: Mutex<List<T>>,
}

mod sys {
use super::*;

fn update_notified<T>(slot: &AtomicUsize, list: &List<T>) {
    let notified = if list.notified < list.items.len() { list.notified } else { usize::MAX };
    slot.store(notified, Ordering::Release);
}

impl<T> crate::Shared<T> {
    pub fn with_inner<R>(&self, f: impl FnOnce(&mut List<T>) -> R) -> R {
        struct ListLock<'a, 'b, T> {
            lock: MutexGuard<'a, List<T>>,
            inner: &'b crate::Shared<T>,
        }

        impl<T> Deref for ListLock<'_, '_, T> {
            type Target = List<T>;
            fn deref(&self) -> &Self::Target {
                &self.lock
            }
        }

        impl<T> DerefMut for ListLock<'_, '_, T> {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.lock
            }
        }

        impl<T> Drop for ListLock<'_, '_, T> {
            fn drop(&mut self) {
                update_notified(&self.inner.notified, &self.lock);
            }
        }

        let mut list = ListLock {
            inner: self,
            lock: self.list.lock().unwrap_or_else(|e| e.into_inner()),
        };
        f(&mut list)
    }
}
}

struct Other(u8);
impl Drop for Other {
    fn drop(&mut self) {
        println!("other {}", self.0);
    }
}

fn main() {
    let shared = Shared { notified: AtomicUsize::new(0), list: Mutex::new(List { items: vec!["a".to_string()], notified: 0 }) };
    let _other = Other(1);
    println!("{}", shared.with_inner(|list| { list.items.push("b".to_string()); list.notified += 1; list.items.len() }));
    println!("{}", shared.notified.load(Ordering::Acquire));
    shared.with_inner(|list| list.notified = 2);
    println!("{}", shared.notified.load(Ordering::Acquire) == usize::MAX);
}
