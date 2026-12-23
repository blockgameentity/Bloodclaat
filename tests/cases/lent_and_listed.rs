//! The address of one lent struct and of a list of the same structs, side by side.
use std::ffi::c_void;

unsafe extern "C" {
    fn memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extent {
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Info<'a> {
    pub count: u64,
    pub one: *const Extent,
    pub all: *const Extent,
    pub marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Info<'a> {
    pub fn new() -> Self {
        Info { count: 0, one: std::ptr::null(), all: std::ptr::null(), marker: std::marker::PhantomData }
    }
    pub fn one(mut self, one: &'a Extent) -> Self {
        self.one = one;
        self
    }
    pub fn all(mut self, all: &'a [Extent]) -> Self {
        self.count = all.len() as u64;
        self.all = all.as_ptr();
        self
    }
}

fn show(info: &Info) -> String {
    let mut one = Extent { width: 0, height: 0 };
    let mut last = Extent { width: 0, height: 0 };
    unsafe {
        memcpy(&mut one as *mut Extent as *mut c_void, info.one as *const c_void, 8);
        memcpy(&mut last as *mut Extent as *mut c_void, info.all.add(info.count as usize - 1) as *const c_void, 8);
    }
    format!("{}x{} {}x{}\n", one.width, one.height, last.width, last.height)
}

pub fn run() -> String {
    let one = Extent { width: 3, height: 4 };
    let all = [Extent { width: 5, height: 6 }, Extent { width: 7, height: 8 }];
    let info = Info::new().one(&one).all(&all);
    show(&info)
}
