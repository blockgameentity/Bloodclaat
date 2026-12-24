// A generic type that only points at itself, or only names itself as what a function takes, links:
// neither is a gap.

use std::ptr::NonNull;
use std::sync::atomic::{AtomicPtr, Ordering};

struct Node<T> {
    value: T,
    next: Option<NonNull<Node<T>>>,
}

struct Shared<T> {
    value: T,
    next: AtomicPtr<Shared<T>>,
}

struct Step<T> {
    value: T,
    by: fn(&Step<T>) -> u32,
}

fn is_last<T>(n: &Node<T>) -> bool {
    n.next.is_none()
}

fn double(s: &Step<u32>) -> u32 {
    s.value * 2
}

fn main() {
    let n = Node { value: 7u32, next: None };
    println!("{} {}", n.value, is_last(&n));
    let shared = Shared { value: 9u32, next: AtomicPtr::new(std::ptr::null_mut()) };
    println!("{} {}", shared.value, shared.next.load(Ordering::Relaxed).is_null());
    let s = Step { value: 21u32, by: double };
    println!("{}", (s.by)(&s));
}
