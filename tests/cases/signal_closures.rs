// A closure in a box whose address C keeps, called through a function given with it and ended by a
// notify, as a signal handler is.
use std::sync::atomic::{AtomicU32, Ordering};
use std::ffi::c_void;

unsafe extern "C" {
    fn qsort_r(
        base: *mut u32,
        n: usize,
        size: usize,
        by: unsafe extern "C" fn(*const c_void, *const c_void, *mut c_void) -> i32,
        arg: *mut c_void,
    );
}


type By = Box<dyn Fn(u32, u32) -> bool>;

unsafe extern "C" fn trampoline(a: *const c_void, b: *const c_void, f: *mut c_void) -> i32 {
    let f: &By = unsafe { &*(f as *const By) };
    let (x, y) = unsafe { (*(a as *const u32), *(b as *const u32)) };
    if f(x, y) {
        -1
    } else if f(y, x) {
        1
    } else {
        0
    }
}

unsafe extern "C" fn notify(data: *mut c_void) {
    drop(unsafe { Box::from_raw(data as *mut By) });
}

struct Handler {
    by: unsafe extern "C" fn(*const c_void, *const c_void, *mut c_void) -> i32,
    data: *mut c_void,
    gone: unsafe extern "C" fn(*mut c_void),
}

fn connect<F: Fn(u32, u32) -> bool + 'static>(f: F) -> Handler {
    let data: Box<By> = Box::new(Box::new(f));
    Handler { by: trampoline, data: Box::into_raw(data) as *mut c_void, gone: notify }
}

fn emit(h: &Handler, v: &mut [u32]) {
    unsafe { qsort_r(v.as_mut_ptr(), v.len(), 4, h.by, h.data) };
}

fn main() {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    let said = "up";
    let up = connect(move |a, b| {
        CALLS.fetch_add(1, Ordering::SeqCst);
        said.len() == 2 && a < b
    });
    let down = connect(|a, b| a > b);
    let mut v = [3u32, 1, 4, 2];
    emit(&up, &mut v);
    println!("{v:?} {}", CALLS.load(Ordering::SeqCst) > 0);
    emit(&down, &mut v);
    println!("{v:?}");
    unsafe { (up.gone)(up.data) };
    unsafe { (down.gone)(down.data) };
}
