// The addresses of leaked objects in an array on the stack, read as a list of references to them.
use std::sync::Mutex;
use std::sync::atomic::{AtomicPtr, Ordering};

struct Waitable { state: Mutex<u32>, max: u32 }
static TABLE: [AtomicPtr<Waitable>; 8] = [const { AtomicPtr::new(std::ptr::null_mut()) }; 8];

fn make(at: usize, count: u32) {
    let leaked: &'static Waitable = Box::leak(Box::new(Waitable { state: Mutex::new(count), max: count + 10 }));
    TABLE[at].store((leaked as *const Waitable).cast_mut(), Ordering::Release);
}

fn object(handle: usize) -> Option<&'static Waitable> {
    if handle >= 8 { return None }
    let ptr = TABLE[handle].load(Ordering::Acquire);
    if ptr.is_null() { None } else { Some(unsafe { &*ptr }) }
}

fn wait(objects: &[&'static Waitable], all: bool) -> u32 {
    let ready = |o: &&'static Waitable| *o.state.lock().unwrap() > 0;
    if all { return if objects.iter().all(ready) { 100 } else { 258 } }
    for (index, found) in objects.iter().enumerate() {
        let mut state = found.state.lock().unwrap();
        if *state > 0 { *state -= 1; return index as u32 }
    }
    258
}

fn wait_multiple(count: u32, handles: *const usize, all: bool) -> u32 {
    let list = unsafe { std::slice::from_raw_parts(handles, count as usize) };
    const INLINE_MAX: usize = 4;
    let mut inline_buf = [std::ptr::null::<Waitable>(); INLINE_MAX];
    let mut heap_buf: Vec<&'static Waitable> = Vec::new();
    let objects: &[&'static Waitable] = if list.len() <= INLINE_MAX {
        for (slot, handle) in inline_buf.iter_mut().zip(list) {
            let Some(found) = object(*handle) else { return u32::MAX };
            *slot = found as *const Waitable;
        }
        unsafe { std::slice::from_raw_parts(inline_buf.as_ptr().cast(), list.len()) }
    } else {
        heap_buf.reserve(list.len());
        for handle in list {
            let Some(found) = object(*handle) else { return u32::MAX };
            heap_buf.push(found);
        }
        &heap_buf
    };
    wait(objects, all)
}

fn main() {
    for (at, count) in [0, 2, 1, 0, 3].into_iter().enumerate() { make(at, count) }
    let few = [0usize, 2, 1];
    let pair = [1usize, 4];
    let none = [7usize];
    let many = [0usize, 3, 0, 3, 4];
    println!("{} {}", wait_multiple(3, few.as_ptr(), false), wait_multiple(3, few.as_ptr(), false));
    println!("{} {}", wait_multiple(3, few.as_ptr(), true), wait_multiple(2, pair.as_ptr(), true));
    println!("{} {}", wait_multiple(5, many.as_ptr(), false), wait_multiple(1, none.as_ptr(), false));
    println!("{} {}", object(4).unwrap().state.lock().unwrap(), object(4).unwrap().max);
}
