//! Plain fields written through a handle, by two threads at once to different fields.

struct Tally {
    left: u64,
    right: u64,
    names: Vec<u64>,
    pair: (u32, u32),
}

fn bump(p: *mut Tally, right: bool) {
    // SAFETY: each thread writes a field of its own.
    unsafe {
        if right {
            (*p).right += 1;
        } else {
            (*p).left += 1;
        }
    }
}

fn set(p: *mut Tally) {
    // SAFETY: nothing else has it now.
    let t = unsafe { &mut *p };
    t.names = vec![t.left, t.right];
    t.pair.1 = 7;
    t.left <<= 1;
}

fn main() {
    let p = Box::into_raw(Box::new(Tally { left: 0, right: 0, names: Vec::new(), pair: (1, 2) }));
    let at = p as usize;
    let other = std::thread::spawn(move || {
        for _ in 0..2000 {
            bump(at as *mut Tally, true);
        }
    });
    for _ in 0..2000 {
        bump(p, false);
    }
    other.join().unwrap();
    set(p);
    // SAFETY: the other thread has ended.
    unsafe {
        println!("{} {} {:?} {:?}", (*p).left, (*p).right, (*p).names, (*p).pair);
        drop(Box::from_raw(p));
    }
}
