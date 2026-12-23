// A thread-local raw pointer is held by each thread, whatever it points at.
use std::cell::Cell;

#[repr(C)]
struct Teb {
    stack: usize,
    seen: std::sync::atomic::AtomicU32,
    last_error: u32,
}

unsafe extern "C" {
    fn calloc(n: usize, size: usize) -> *mut u8;
}

thread_local! {
    static CURRENT: Cell<*mut Teb> = const { Cell::new(std::ptr::null_mut()) };
    static LAST: Cell<u32> = const { Cell::new(0) };
}

fn current() -> *mut Teb {
    CURRENT.get()
}

fn set_last_error(code: u32) {
    let teb = current();
    if teb.is_null() {
        return LAST.set(code);
    }
    unsafe { (*teb).last_error = code };
}

fn last_error() -> u32 {
    let teb = current();
    if teb.is_null() {
        return LAST.get();
    }
    unsafe { (*teb).last_error }
}

fn main() {
    set_last_error(5);
    println!("{}", last_error());
    let teb = unsafe { calloc(1, std::mem::size_of::<Teb>()) } as *mut Teb;
    CURRENT.set(teb);
    set_last_error(9);
    println!("{} {}", last_error(), LAST.get());
    std::thread::spawn(|| println!("{} {}", current().is_null(), last_error())).join().unwrap();
}
