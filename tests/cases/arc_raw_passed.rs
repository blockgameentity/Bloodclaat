//! A pointer from `Arc::into_raw` kept as a number or a `void *`, and one to an `Arc<Mutex<T>>`.

use std::ffi::c_void;
use std::sync::{Arc, Mutex};

struct Port {
    hits: Mutex<u32>,
}

type Data = Mutex<Vec<u32>>;

fn create(out: &mut *const Port) {
    let port = Arc::new(Port { hits: Mutex::new(0) });
    *out = Arc::into_raw(port);
}

fn share(p: *const c_void) -> Arc<Port> {
    unsafe {
        Arc::increment_strong_count(p.cast::<Port>());
        Arc::from_raw(p.cast::<Port>())
    }
}

fn step(context: *mut c_void) {
    let state = context.cast::<Data>().cast_const();
    let held = unsafe {
        Arc::increment_strong_count(state);
        Arc::from_raw(state)
    };
    held.lock().unwrap().push(7);
    println!("step {:?} {}", held.lock().unwrap(), Arc::strong_count(&held));
}

fn main() {
    let mut handle: *const Port = std::ptr::null();
    create(&mut handle);
    let first = share(handle.cast());
    let second = share(handle.cast());
    *first.hits.lock().unwrap() += 1;
    *second.hits.lock().unwrap() += 1;
    println!("{} {}", *first.hits.lock().unwrap(), Arc::strong_count(&second));
    drop(second);
    unsafe { Arc::decrement_strong_count(handle) };
    println!("{}", Arc::strong_count(&first));

    let state: Arc<Data> = Arc::new(Mutex::new(Vec::new()));
    let context = Arc::into_raw(state);
    step(context.cast_mut().cast());
    step(context.cast_mut().cast());
    let last = unsafe { Arc::from_raw(context) };
    println!("{:?} {}", last.lock().unwrap(), Arc::strong_count(&last));
}
