use std::ffi::c_void;
use std::mem::MaybeUninit;

unsafe extern "C" {
    fn memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void;
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Handle(pub u64);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extent {
    pub width: u32,
    pub height: u32,
}

struct Code(i32);

impl Code {
    fn take<T>(self, value: MaybeUninit<T>) -> Option<T> {
        if self.0 == 0 {
            Some(unsafe { value.assume_init() })
        } else {
            None
        }
    }
}

fn copy(to: *mut c_void, from: *const u64) -> Code {
    unsafe {
        memcpy(to as *mut c_void, from as *const c_void, 8);
    }
    Code(0)
}

fn handle() -> Option<Handle> {
    let from = 77u64;
    let mut out = MaybeUninit::<Handle>::uninit();
    copy(out.as_mut_ptr().cast(), &from).take(out)
}

fn main() {
    println!("{}", handle().unwrap().0);
    let from = 0x0000_0002_0000_0001u64;
    let mut extent = MaybeUninit::<Extent>::uninit();
    let code = copy(extent.as_mut_ptr().cast(), &from);
    let e = code.take(extent).unwrap();
    println!("{} {}", e.width, e.height);
    let mut failed = MaybeUninit::<Handle>::uninit();
    let _ = copy(failed.as_mut_ptr().cast(), &from);
    println!("{}", Code(1).take(failed).is_none());
    let mut address = MaybeUninit::<*const u8>::uninit();
    let zero = 0u64;
    copy(address.as_mut_ptr().cast(), &zero);
    println!("{}", unsafe { address.assume_init() }.is_null());
}
