//! `format!` holds a reference to a place behind a raw pointer: it is read once every argument has run.
#[repr(C)]
struct Counter {
    n: u32,
    step: u64,
}

fn bump(c: *mut Counter) -> u32 {
    unsafe {
        (*c).n += 1;
        (*c).n * 10
    }
}

fn raise(n: *mut u32) -> u32 {
    unsafe {
        *n += 5;
        *n * 100
    }
}

fn main() {
    let mut counter = Counter { n: 1, step: 9 };
    let c = &raw mut counter;
    let n = Box::into_raw(Box::new(3u32));
    unsafe {
        println!("{} {}", (*c).n, bump(c));
        println!("{} {} {}", bump(c), (*c).n, bump(c));
        println!("{0} {1} {0}", (*c).n, bump(c));
        println!("{} {}", *n, raise(n));
        println!("{:>4}|{:?}|{}", *n, Some(raise(n)), raise(n));
        let read = (*c).n;
        println!("{read} {} {}", bump(c), (*c).step);
        assert_eq!((*c).n, 6, "{} {}", (*c).n, bump(c));
        drop(Box::from_raw(n));
    }
}
