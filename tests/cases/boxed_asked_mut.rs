// A handle given out as a raw pointer, whose object is changed through `as_mut` of the pointer and read through `as_ref`.
use std::ffi::{c_char, CStr, CString};

struct Update {
    name: String,
    changes: Vec<(String, Option<Vec<u8>>)>,
}

impl Update {
    fn submit(&self) -> i32 {
        for (name, data) in &self.changes {
            println!("{} {name} {data:?}", self.name);
        }
        self.changes.len() as i32
    }
}

fn get<'a, T>(handle: *const T) -> Option<&'a T> {
    unsafe { handle.as_ref() }
}
fn give<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}
fn take<T>(handle: *mut T) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
fn put<T>(out: *mut *mut T, handle: *mut T) -> i32 {
    if out.is_null() {
        take(handle);
        return -5;
    }
    unsafe { out.write(handle) };
    0
}
fn text(at: *const c_char) -> Option<String> {
    if at.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(at) }.to_str().ok().map(str::to_owned)
}

extern "C" fn create(name: *const c_char, out: *mut *mut Update) -> i32 {
    let Some(name) = text(name) else {
        return -1;
    };
    put(out, give(Update { name, changes: Vec::new() }))
}

extern "C" fn write_blob(update: *mut Update, name: *const c_char, data: *const u8, size: usize) -> i32 {
    let (Some(update), Some(name)) = (unsafe { update.as_mut() }, text(name)) else {
        return -1;
    };
    if name.is_empty() || (data.is_null() && size > 0) {
        return -2;
    }
    let data = if size == 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(data, size) }.to_vec() };
    update.changes.push((name, Some(data)));
    0
}

extern "C" fn delete_blob(update: *mut Update, name: *const c_char) -> i32 {
    match (unsafe { update.as_mut() }, text(name)) {
        (Some(update), Some(name)) if !name.is_empty() => {
            update.changes.push((name, None));
            0
        }
        _ => -1,
    }
}

extern "C" fn submit(update: *const Update) -> i32 {
    get(update).map_or(-1, Update::submit)
}

fn main() {
    let (first, blob, empty) = (CString::new("first").unwrap(), CString::new("blob").unwrap(), CString::new("").unwrap());
    let out = Box::into_raw(Box::new(std::ptr::null_mut::<Update>()));
    let none = std::ptr::null_mut::<Update>();
    println!("{} {} {}", create(std::ptr::null(), out), create(first.as_ptr(), std::ptr::null_mut()), create(first.as_ptr(), out));
    let update = unsafe { *out };
    let data = [1u8, 2, 3];
    println!("{} {}", write_blob(update, blob.as_ptr(), data.as_ptr(), 3), write_blob(update, empty.as_ptr(), data.as_ptr(), 3));
    println!("{} {}", write_blob(update, blob.as_ptr(), std::ptr::null(), 2), write_blob(update, first.as_ptr(), std::ptr::null(), 0));
    println!("{} {}", write_blob(none, blob.as_ptr(), data.as_ptr(), 3), write_blob(update, std::ptr::null(), data.as_ptr(), 3));
    println!("{} {} {}", delete_blob(update, blob.as_ptr()), delete_blob(update, empty.as_ptr()), delete_blob(none, blob.as_ptr()));
    println!("{} {}", submit(update), submit(none));
    take(update);
    take(none);
}
