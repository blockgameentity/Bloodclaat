// A box handed to the function that makes it raw, and a generic release that ends a box of
// whatever type the caller names: each struct lives where C can have it, and is dropped as itself.
#[repr(C)]
struct Fence {
    refs: u32,
    value: u64,
}

impl Drop for Fence {
    fn drop(&mut self) {
        println!("fence {} closed", self.value);
    }
}

#[repr(C)]
struct Queue {
    refs: u32,
    kind: u32,
}

impl Drop for Queue {
    fn drop(&mut self) {
        println!("queue {} closed", self.kind);
    }
}

type This = *const u8;

fn hand_out<T>(object: Box<T>) -> This {
    Box::into_raw(object).cast_const().cast()
}

fn release_boxed<T>(this: This, last: bool) {
    println!("release");
    if last {
        drop(unsafe { Box::from_raw(this.cast_mut().cast::<T>()) });
    }
}

fn main() {
    let made = Box::new(Fence { refs: 2, value: 5 });
    let fence = hand_out(made);
    let queue = hand_out(Box::new(Queue { refs: 1, kind: 3 }));
    let read = unsafe { &*fence.cast::<Fence>() };
    println!("{} {}", read.refs, read.value);
    release_boxed::<Fence>(fence, false);
    release_boxed::<Queue>(queue, true);
    release_boxed::<Fence>(fence, true);
}
