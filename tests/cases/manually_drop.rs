//! `ManuallyDrop`: what it holds is not dropped with it, and is once it is taken out.
use std::mem::ManuallyDrop;
use std::rc::Rc;

struct Told(&'static str);

impl Drop for Told {
    fn drop(&mut self) {
        println!("{} ends", self.0);
    }
}

struct Lent {
    held: ManuallyDrop<Told>,
    beside: Told,
}

fn opened(kept: ManuallyDrop<Told>) -> usize {
    let told = ManuallyDrop::into_inner(kept);
    told.0.len()
}

/// As the two backends of aes: which of them is there, the holder knows, and ends it.
union Either {
    left: ManuallyDrop<Told>,
    right: ManuallyDrop<Pair>,
}

struct Pair(Told, Told);

struct Backed {
    inner: Either,
    left: bool,
}

impl Drop for Backed {
    fn drop(&mut self) {
        if self.left {
            unsafe { ManuallyDrop::drop(&mut self.inner.left) }
        } else {
            unsafe { ManuallyDrop::drop(&mut self.inner.right) }
        }
    }
}

fn main() {
    drop(Backed { inner: Either { left: ManuallyDrop::new(Told("left")) }, left: true });
    drop(Backed { inner: Either { right: ManuallyDrop::new(Pair(Told("first"), Told("second"))) }, left: false });
    let mut ended = ManuallyDrop::new(Told("ended"));
    unsafe { ManuallyDrop::drop(&mut ended) };
    println!("after");
    let mut kept = ManuallyDrop::new(Told("taken"));
    let taken = unsafe { ManuallyDrop::take(&mut kept) };
    println!("has {}", taken.0);
    drop(taken);

    let _never = ManuallyDrop::new(Told("never"));
    println!("{}", opened(ManuallyDrop::new(Told("opened"))));
    let lent = Lent { held: ManuallyDrop::new(Told("held")), beside: Told("beside") };
    println!("{} {}", lent.held.0, lent.beside.0);
    drop(lent);

    let mut text = ManuallyDrop::new(String::from("a"));
    text.push('b');
    let copy = text.clone();
    text.push_str("c");
    println!("{} {} {}", *text, copy.len(), *copy == *text);
    unsafe { ManuallyDrop::drop(&mut text) };

    let mut number = ManuallyDrop::new(4u32);
    let before = number;
    *number += 1;
    println!("{} {} {}", *before, *number, before < number);

    // An owner that never gives up its part, and one that does.
    let shared = Rc::new(Told("kept"));
    let kept = ManuallyDrop::new(shared.clone());
    println!("{}", kept.0);
    drop(shared);
    println!("still {}", kept.0);
    let shared = Rc::new(Told("shared"));
    let given = ManuallyDrop::into_inner(ManuallyDrop::new(shared.clone()));
    drop(shared);
    println!("still {}", given.0);
    drop(given);
    println!("done");
}
