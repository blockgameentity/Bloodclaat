//! The address of a list put in a C struct that is only lent to a C function pointer, in a closure that captures the list too.
use std::cell::RefCell;
#[repr(C)]
struct Binary { code: *const u32, word_count: usize }
#[repr(C)]
struct Diagnostic { position: usize, error: *const std::ffi::c_char }
struct Api {
    validate: unsafe extern "C" fn(*mut u8, *const Binary, *mut *mut Diagnostic) -> i32,
    destroy: unsafe extern "C" fn(*mut Diagnostic),
}
unsafe extern "C" fn validate(_: *mut u8, b: *const Binary, out: *mut *mut Diagnostic) -> i32 {
    unsafe { *out = std::ptr::null_mut(); *(*b).code as i32 + (*b).word_count as i32 }
}
unsafe extern "C" fn destroy(_: *mut Diagnostic) {}
struct Local { contexts: [*mut u8; 2] }
impl Local { fn new(_: &Api) -> Option<Local> { Some(Local { contexts: [std::ptr::null_mut(); 2] }) } }
thread_local! { static LOCAL: RefCell<Option<Local>> = const { RefCell::new(None) }; }
fn run(api: &Api, words: Vec<u32>, slot: usize) -> Option<i32> {
    LOCAL.with(|local| {
        let mut local = local.borrow_mut();
        if local.is_none() { *local = Local::new(api); }
        let local = local.as_ref()?;
        let binary = Binary { code: words.as_ptr(), word_count: words.len() };
        let mut diagnostic: *mut Diagnostic = std::ptr::null_mut();
        let result = unsafe { (api.validate)(local.contexts[slot], &binary, &mut diagnostic) };
        if !diagnostic.is_null() { unsafe { (api.destroy)(diagnostic) }; }
        Some(result)
    })
}

fn main() {
    let api = Api { validate, destroy };
    println!("{:?}", run(&api, vec![5, 6, 7], 1));
    plain();
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Plain { code: *const u32, count: usize }
type Check = unsafe extern "C" fn(*const Plain, *mut u32, *mut *mut u32) -> i32;
struct One { check: Check }
unsafe extern "C" fn check(b: *const Plain, out: *mut u32, _: *mut *mut u32) -> i32 {
    unsafe { *out = *(*b).code + (*b).count as u32 };
    3
}
fn call(api: &One, words: &[u32]) -> (i32, u32) {
    let binary = Plain { code: words.as_ptr(), count: words.len() };
    let mut seen = 0u32;
    let mut diagnostic: *mut u32 = std::ptr::null_mut();
    let r = unsafe { (api.check)(&binary, &mut seen, &mut diagnostic) };
    if !diagnostic.is_null() { return (9, 9); }
    (r, seen)
}
fn plain() {
    let api = One { check };
    println!("{:?}", call(&api, &[5, 6, 7]));
}
