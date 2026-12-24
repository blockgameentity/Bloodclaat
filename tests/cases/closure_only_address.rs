// A closure that only takes the address of what it is lent, to chain it onto a struct C reads: C
// writes into the caller's struct, as a Vulkan query does through `p_next`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Answer {
    count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Query {
    kind: u32,
    next: *mut u8,
}

unsafe extern "C" {
    fn memset(to: *mut u8, byte: i32, n: usize) -> *mut u8;
}

fn main() {
    let ask = |out: &mut Answer| -> u32 {
        let mut query = Query { kind: 3, next: std::ptr::null_mut() };
        query.next = std::ptr::from_mut(out).cast();
        unsafe { memset(query.next, 9, 1) };
        query.kind
    };
    let mut first = Answer { count: 0 };
    let mut second = Answer { count: 1 };
    let a = ask(&mut first);
    let b = ask(&mut second);
    println!("{a} {b} {} {}", first.count, second.count);
}
