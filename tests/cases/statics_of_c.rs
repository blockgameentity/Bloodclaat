// Statics of C that a body or a module declares, under their own names or another: read, written, and as
// the atomics they are used as.
use std::sync::atomic::{AtomicI32, Ordering};

unsafe extern "C" {
    static mut optind: i32;
}

fn turned_on(by: i32) -> i32 {
    unsafe extern "C" {
        #[link_name = "opterr"]
        static errors_are_shown: AtomicI32;
    }
    let flag = unsafe { &errors_are_shown };
    flag.fetch_add(by, Ordering::Relaxed);
    unsafe { errors_are_shown.load(Ordering::Relaxed) }
}

fn plain() -> i32 {
    unsafe extern "C" {
        static opterr: i32;
    }
    unsafe { opterr }
}

fn main() {
    println!("{} {}", unsafe { optind }, plain());
    unsafe { optind += 4 };
    println!("{} {} {}", unsafe { optind }, turned_on(6), plain());
    unsafe extern "C" {
        #[link_name = "optopt"]
        static chosen: AtomicI32;
    }
    unsafe { &chosen }.store(5, Ordering::SeqCst);
    println!("{}", unsafe { &chosen }.swap(7, Ordering::SeqCst));
}
