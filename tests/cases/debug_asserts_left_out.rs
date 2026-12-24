//! A release build's `debug_assert!` and `cfg!(debug_assertions)`: the branch that never runs is not
//! translated, so what only it does is no gap.

#[repr(C)]
struct Object {
    class: *const u8,
    count: u32,
}

/// `T` is opaque: only the assert, which a release build leaves out, looks behind the pointer.
fn held<T>(ptr: &*mut T) -> bool {
    debug_assert!(!ptr.is_null());
    debug_assert_ne!(unsafe { (*(*ptr as *const Object)).count }, 0);
    debug_assert_eq!(std::mem::size_of::<*mut T>(), 8, "{}", unsafe { *(*ptr as *const u32) });
    !ptr.is_null()
}

fn which(n: u32) -> u32 {
    let chosen = if cfg!(debug_assertions) { n + 1 } else { n * 2 };
    if cfg!(debug_assertions) {
        return 0;
    }
    chosen
}

pub fn run() -> String {
    let ptr: *mut u8 = std::ptr::null_mut();
    format!("{} {}\n", held(&ptr), which(21) + unsupported(ptr))
}

fn unsupported(p: *const u8) -> u32 {
    if cfg!(debug_assertions) {
        return unsafe { *(p as *const u32) } + unsafe { std::mem::transmute::<*const u8, fn() -> u32>(p)() };
    }
    7
}
