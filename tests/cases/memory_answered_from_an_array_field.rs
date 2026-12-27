//! The items of a C struct's array, as many as it says, answered as a slice; the empty one for a null pointer.
#[repr(C)]
struct FdSet {
    count: u32,
    sockets: [u64; 8],
}

fn set_sockets<'a>(set: *mut FdSet) -> &'a mut [u64] {
    if set.is_null() {
        return &mut [];
    }
    unsafe {
        let count = (*set).count as usize;
        std::slice::from_raw_parts_mut((*set).sockets.as_mut_ptr(), count)
    }
}

extern "C" fn is_set(s: u64, set: *mut FdSet) -> i32 {
    set_sockets(set).contains(&s) as i32
}

fn main() {
    let mut set = FdSet {
        count: 3,
        sockets: [5; 8],
    };
    let at: *mut FdSet = &mut set;
    println!("{} {}", is_set(5, at), is_set(6, at));
    let all = set_sockets(at);
    all[1] = 6;
    all[2] += 2;
    println!(
        "{} {} {}",
        is_set(6, at),
        is_set(7, at),
        is_set(5, std::ptr::null_mut())
    );
    for (i, &s) in set_sockets(at).iter().enumerate() {
        println!("{i} {s}");
    }
    let mut sum = 0;
    for k in 0..3 {
        sum += set_sockets(at)[k];
    }
    println!("{sum} {}", set_sockets(std::ptr::null_mut()).len());
    println!("{:?}", unsafe { (*at).sockets });
}
