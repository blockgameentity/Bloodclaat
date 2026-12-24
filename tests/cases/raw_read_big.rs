#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Pair {
    low: u64,
    high: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Area {
    xmm: [Pair; 16],
    reserved: [u8; 96],
    handler: Option<unsafe extern "C" fn(u64) -> u64>,
    words: [u64; 70],
}

unsafe extern "C" fn double(x: u64) -> u64 {
    x * 2
}

fn sum(a: &Area) -> u64 {
    let mut n = 0;
    for p in &a.xmm {
        n += p.low + p.high;
    }
    for b in a.reserved {
        n += b as u64;
    }
    for w in a.words {
        n += w;
    }
    match a.handler {
        Some(f) => unsafe { f(n) },
        None => n,
    }
}

fn take(at: *const Area) -> u64 {
    let copy = unsafe { *at };
    let seen = unsafe { &*at };
    sum(&copy) + sum(seen)
}

fn put(at: *mut Area, from: *const Area) {
    unsafe {
        let mut next = *from;
        next.reserved[1] = 40;
        next.words[68] = 100;
        *at = next;
    }
}

fn main() {
    let mut a = Area {
        xmm: [Pair { low: 1, high: 2 }; 16],
        reserved: [3; 96],
        handler: Some(double),
        words: [5; 70],
    };
    a.reserved[95] = 9;
    a.words[69] = 11;
    let layout = std::alloc::Layout::from_size_align(std::mem::size_of::<Area>(), 16).unwrap();
    let first = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Area;
    let second = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Area;
    unsafe {
        *first = a;
        *second = a;
    }
    println!("{}", take(first));
    put(first, second);
    println!("{} {} {}", take(first), unsafe { (*first).reserved[1] }, unsafe { (*first).words[68] });
    a.handler = None;
    unsafe { *second = a };
    put(first, second);
    println!("{}", take(first));
    unsafe { std::alloc::dealloc(first as *mut u8, layout) };
    unsafe { std::alloc::dealloc(second as *mut u8, layout) };
}
