use std::ffi::{c_char, c_int};

#[repr(C)]
struct LongOption {
    name: *const c_char,
    has_arg: c_int,
    flag: *mut c_int,
    val: c_int,
}

struct Wrapper<T>(T);
unsafe impl<T> Sync for Wrapper<T> {}

static mut OPTIONS: Wrapper<[LongOption; 3]> = Wrapper([
    LongOption { name: b"alpha\0" as *const u8 as *const c_char, has_arg: 0, flag: std::ptr::null_mut(), val: 65 },
    LongOption { val: 66, flag: std::ptr::null_mut(), has_arg: 1, name: b"beta\0" as *const u8 as *const c_char },
    LongOption { name: std::ptr::null(), has_arg: 0, flag: std::ptr::null_mut(), val: 0 },
]);

static mut ARGS: Wrapper<[*const c_char; 4]> = Wrapper([
    b"prog\0" as *const u8 as *const c_char,
    b"--beta=seven\0" as *const u8 as *const c_char,
    b"--alpha\0" as *const u8 as *const c_char,
    std::ptr::null(),
]);

#[repr(C)]
struct Holder {
    args: *const *const c_char,
    options: *const LongOption,
    count: c_int,
}

unsafe impl Sync for Holder {}

static mut HOLDER: Holder = unsafe { Holder { args: ARGS.0.as_ptr(), options: &OPTIONS as *const Wrapper<[LongOption; 3]> as *const LongOption, count: -(3) } };

unsafe extern "C" {
    fn getopt_long(argc: c_int, argv: *const *const c_char, short: *const c_char, long: *const LongOption, index: *mut c_int) -> c_int;
    fn memcmp(a: *const Holder, b: *const Holder, n: usize) -> c_int;
}

pub fn run() -> String {
    let mut out = String::new();
    loop {
        let c = unsafe { getopt_long(3, ARGS.0.as_ptr(), c"".as_ptr(), OPTIONS.0.as_ptr(), std::ptr::null_mut()) };
        if c < 0 {
            break;
        }
        out += &format!("{c} ");
    }
    out += &format!("{}", unsafe { memcmp(&HOLDER, &HOLDER as *const Holder, 8) });
    out += &cycle::same();
    out
}

mod cycle {
    #[repr(C)]
    pub struct Node {
        pub next: *const Node,
        pub id: i32,
    }
    unsafe impl Sync for Node {}

    pub static A: Node = Node { next: &B as *const Node, id: 1 };
    pub static B: Node = Node { next: &A as *const Node, id: 2 };
    pub static C: Node = Node { next: &B, id: 1 };

    unsafe extern "C" {
        fn memcmp(a: *const Node, b: *const Node, n: usize) -> i32;
    }

    pub fn same() -> String {
        unsafe { format!(" {} {}", memcmp(&A, &C, 12), memcmp(&A, &B, 12) != 0) }
    }
}
