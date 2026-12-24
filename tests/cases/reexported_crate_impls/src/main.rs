// The compiler names a type of a re-exported crate by that crate's own name, not the name it is handed on by.
use glue::{ffi, FromPtr};

struct Widget(u32);

glue::object!(Widget);

pub fn run() -> String {
    let w = unsafe { <Widget as FromPtr<*mut ffi::Thing>>::from_ptr(7usize as *mut ffi::Thing) };
    format!("{}\n", w.0)
}

fn main() {
    print!("{}", run());
}
