//! A boxed struct with lists and strings in it, changed through `as_mut` on its raw pointer, and made and ended by
//! generic functions.

use std::path::PathBuf;

struct Update {
    name: String,
    dir: PathBuf,
    display: Option<String>,
    changes: Vec<(String, Option<Vec<u8>>)>,
}

impl Update {
    fn total(&self) -> usize {
        self.changes.iter().map(|(_, d)| d.as_ref().map_or(0, Vec::len)).sum()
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

fn text(s: &str) -> Option<String> {
    if s == "-" { None } else { Some(s.to_string()) }
}

extern "C" fn write_blob(update: *mut Update, data: *const u8, size: usize) -> i32 {
    let (Some(update), Some(name)) = (unsafe { update.as_mut() }, text(if size == 3 { "-" } else { "blob" })) else {
        return -1;
    };
    if size > 4 {
        return -2;
    }
    let data = unsafe { std::slice::from_raw_parts(data, size) }.to_vec();
    update.changes.push((name, Some(data)));
    0
}

extern "C" fn delete_blob(update: *mut Update, name: i32) -> i32 {
    match (unsafe { update.as_mut() }, text(if name == 0 { "-" } else { "gone" })) {
        (Some(update), Some(name)) if !name.is_empty() => {
            update.changes.push((name, None));
            0
        }
        _ => -1,
    }
}

extern "C" fn rename(update: *mut Update, longer: bool) -> usize {
    let Some(update) = (unsafe { update.as_mut() }) else {
        return 0;
    };
    if longer {
        update.name.push_str("er");
        update.display = Some(update.name.clone());
    }
    update.name.len()
}

fn show(update: *const Update) {
    match get(update) {
        Some(u) => println!("{} {} {:?} {:?} {}", u.name, u.dir.display(), u.display, u.changes, u.total()),
        None => println!("no update"),
    }
}

fn main() {
    let u = give(Update { name: "low".to_string(), dir: PathBuf::from("saves"), display: None, changes: Vec::new() });
    let bytes = [1u8, 2, 3, 4, 5];
    for size in [2, 3, 5, 0, 4] {
        println!("{}", write_blob(u, bytes.as_ptr(), size));
    }
    println!("{} {}", delete_blob(u, 1), delete_blob(u, 0));
    println!("{} {}", rename(u, false), rename(u, true));
    show(u);
    println!("{} {}", get(u).map_or(0, Update::total), get(std::ptr::null()).map_or(7, Update::total));
    println!("{} {}", write_blob(std::ptr::null_mut(), bytes.as_ptr(), 1), delete_blob(std::ptr::null_mut(), 1));
    println!("{}", rename(std::ptr::null_mut(), true));
    show(std::ptr::null());
    take(u);
    take::<Update>(std::ptr::null_mut());
}
