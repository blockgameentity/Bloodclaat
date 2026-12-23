use std::ffi::{c_char, c_void};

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
    pub count: u32,
    pub values: *const u32,
    pub extent: *const Extent,
    pub names: *const *const c_char,
    pub out: *mut u32,
    pub marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Info<'a> {
    pub fn new() -> Self {
        Info { count: 0, values: std::ptr::null(), extent: std::ptr::null(), names: std::ptr::null(), out: std::ptr::null_mut(), marker: std::marker::PhantomData }
    }
    pub fn values(mut self, values: &'a [u32]) -> Self {
        self.count = values.len() as u32;
        self.values = values.as_ptr();
        self
    }
    pub fn extent(mut self, extent: &'a Extent) -> Self {
        self.extent = extent;
        self
    }
    pub fn names(mut self, names: &'a [*const c_char]) -> Self {
        self.names = names.as_ptr();
        self
    }
    pub fn out(mut self, out: &'a mut [u32]) -> Self {
        self.out = out.as_mut_ptr();
        self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Three {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

/// Reads back through every pointer, as the other side of a C interface would.
fn show(info: &Info) {
    let mut values = Three { a: 0, b: 0, c: 0 };
    let mut extent = Extent { width: 0, height: 0 };
    unsafe {
        memcpy(&mut values as *mut _ as *mut c_void, info.values as *const c_void, 12);
        memcpy(&mut extent as *mut _ as *mut c_void, info.extent as *const c_void, 8);
        let name = *info.names;
        println!("{} {} {} {} {}x{} {}", info.count, values.a, values.b, values.c, extent.width, extent.height, *name);
    }
}

fn fill(info: &Info, from: &[u32; 2]) {
    unsafe {
        memcpy(info.out as *mut c_void, from.as_ptr() as *const c_void, 8);
    }
}

/// Takes stack and heap that a freed value would have left.
fn noise(n: u32) -> u32 {
    let list = vec![n; 3];
    let array = [n + 1; 3];
    let extent = Extent { width: n, height: n };
    list.iter().sum::<u32>() + array[2] + extent.height
}

fn wrapped<'a>(values: &'a [u32], extent: &'a Extent) -> Info<'a> {
    Info::new().values(values).extent(extent)
}

struct Config {
    values: Vec<u32>,
    extent: Extent,
}

fn from_config(config: &Config) {
    let names = [c"cfg".as_ptr()];
    let info = Info::new().values(&config.values).extent(&config.extent).names(&names);
    println!("{}", noise(50));
    show(&info);
}

fn main() {
    let values = [1u32, 2, 3];
    let extent = Extent { width: 640, height: 480 };
    let names = [c"a".as_ptr()];
    let info = Info::new().values(&values).extent(&extent).names(&names);
    println!("{}", noise(7));
    show(&info);

    let list = vec![4u32, 5, 6];
    let second = Extent { width: 3, height: 4 };
    let through = wrapped(&list, &second).names(&names);
    println!("{}", noise(9));
    show(&through);

    let mut written = vec![0u32; 2];
    {
        let out = Info::new().out(&mut written);
        fill(&out, &[8, 9]);
    }
    println!("{written:?}");

    from_config(&Config { values: vec![7, 7, 7], extent: Extent { width: 1, height: 1 } });
}
