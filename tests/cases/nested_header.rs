use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

#[repr(C)]
struct Object {
    kind: u32,
    refs: AtomicU32,
    label: String,
}

impl Object {
    fn new(kind: u32) -> Object {
        Object { kind, refs: AtomicU32::new(1), label: format!("o{kind}") }
    }
}

#[repr(C)]
struct Fence {
    object: Object,
    value: AtomicU64,
    name: String,
}

impl Drop for Fence {
    fn drop(&mut self) {
        println!("drop fence {}", self.name);
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        println!("drop object {}", self.label);
    }
}

fn value_of(this: *mut Object) -> u64 {
    let fence = unsafe { &*this.cast::<Fence>() };
    fence.value.load(Ordering::SeqCst)
}

fn add_ref(this: *mut Object) -> u32 {
    unsafe { &*this }.refs.fetch_add(1, Ordering::SeqCst) + 1
}

fn main() {
    let fence = Box::into_raw(Box::new(Fence { object: Object::new(7), value: AtomicU64::new(3), name: "f".to_string() }));
    println!("{}", add_ref(fence.cast::<Object>()));
    println!("{} {}", unsafe { (*fence).object.kind }, unsafe { &*fence }.object.refs.load(Ordering::SeqCst));
    let header: *const Object = unsafe { &(*fence).object };
    println!("{}", unsafe { (*header).kind });
    println!("{}", value_of(fence.cast::<Object>()));
    println!("{}", std::ptr::eq(fence.cast::<Object>(), &unsafe { &*fence }.object));
    println!("{}", std::ptr::from_ref::<Fence>(unsafe { &*fence }) as usize == fence as usize);
    println!("{}", unsafe { &*fence }.object.label);
    unsafe { (*fence).value.store(9, Ordering::SeqCst) };
    println!("{} {}", unsafe { &*fence }.value.load(Ordering::SeqCst), unsafe { &*fence }.name);
    drop(unsafe { Box::from_raw(fence) });
    println!("end");
}
