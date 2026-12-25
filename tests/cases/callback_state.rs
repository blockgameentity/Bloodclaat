// A function C calls reaches the statics main has been changing, on the thread that called C.
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static SEEN: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static COUNT: AtomicU32 = AtomicU32::new(5);

unsafe extern "C" {
    fn qsort(base: *mut u32, n: usize, size: usize, by: unsafe extern "C" fn(*const u32, *const u32) -> i32);
}

unsafe extern "C" fn by(a: *const u32, b: *const u32) -> i32 {
    COUNT.fetch_add(1, Ordering::SeqCst);
    SEEN.lock().unwrap().push(1);
    let (x, y) = unsafe { (*a, *b) };
    if x < y { -1 } else if x > y { 1 } else { 0 }
}

fn main() {
    let mut v = [3u32, 1, 2];
    unsafe { qsort(v.as_mut_ptr(), v.len(), 4, by) };
    let n = SEEN.lock().unwrap().len() as u32;
    println!("{v:?} {} {}", n > 0, COUNT.load(Ordering::SeqCst) - 5 == n);
    let other = std::thread::spawn(|| {
        let mut v = [9u32, 7, 8, 6];
        unsafe { qsort(v.as_mut_ptr(), v.len(), 4, by) };
        v
    });
    let v = other.join().unwrap();
    let m = SEEN.lock().unwrap().len() as u32;
    println!("{v:?} {} {}", m > n, COUNT.load(Ordering::SeqCst) - 5 == m);
}
