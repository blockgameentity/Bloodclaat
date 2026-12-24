// A generic type that only points at itself, or only names itself as what a function takes, links:
// neither is a gap.

use std::ptr::NonNull;

struct Node<T> {
    value: T,
    next: Option<NonNull<Node<T>>>,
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
    let s = Step { value: 21u32, by: double };
    println!("{}", (s.by)(&s));
}
