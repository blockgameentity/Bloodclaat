// The address of a list put in a field of a C struct, which calls are then lent: the list is filled
// through it and answered.
#[repr(C)]
#[derive(Clone, Copy)]
struct Query {
    count: u32,
    modes: *mut u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn mark(at: *mut u32, i: u32) {
    unsafe { *at.add(i as usize) = 40 + i };
}

fn ask(q: &mut Query) -> bool {
    if q.modes.is_null() {
        q.count = 3;
        return true;
    }
    let junk = vec![9u32; 3];
    for i in 0..q.count {
        mark(q.modes, i);
    }
    junk.len() == 3
}

fn modes(fail: bool) -> Vec<u32> {
    let mut count = Query { count: 0, modes: std::ptr::null_mut() };
    if !ask(&mut count) || count.count == 0 {
        return Vec::new();
    }
    let mut modes = vec![0u32; count.count as usize + 1];
    let mut filled = Query { count: 0, modes: std::ptr::null_mut() };
    filled.count = count.count;
    filled.modes = modes.as_mut_ptr();
    if !ask(&mut filled) || fail {
        return Vec::new();
    }
    modes.truncate(filled.count as usize);
    modes
}

fn main() {
    println!("{:?} {:?}", modes(false), modes(true));
}
