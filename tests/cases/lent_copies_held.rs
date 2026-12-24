// What a C struct is lent where no local holds it: what a pattern binds, a range, `from_ref` of a
// field or a parameter. The struct still reads it after the block that lent it has ended.
use std::ffi::c_void;

unsafe extern "C" {
    fn memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Info<'a> {
    pub count: u32,
    pub values: *const u32,
    pub marks: *const u32,
    pub mark_count: u32,
    pub marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Info<'a> {
    pub fn new() -> Self {
        Info { count: 0, values: std::ptr::null(), marks: std::ptr::null(), mark_count: 0, marker: std::marker::PhantomData }
    }
    pub fn values(mut self, values: &'a [u32]) -> Self {
        self.count = values.len() as u32;
        self.values = values.as_ptr();
        self
    }
    pub fn marks(mut self, marks: &'a [u32]) -> Self {
        self.mark_count = marks.len() as u32;
        self.marks = marks.as_ptr();
        self
    }
}

struct Holder {
    mark: u32,
}

fn read(at: *const u32, i: usize) -> u32 {
    let mut out = [0u32];
    unsafe { memcpy(out.as_mut_ptr().cast(), at.add(i).cast(), 4) };
    out[0]
}

fn show(info: &Info) {
    let junk: Vec<u32> = (0..3).map(|i| 900 + i).collect();
    for i in 0..info.count as usize {
        print!("{} ", read(info.values, i));
    }
    for i in 0..info.mark_count as usize {
        print!("m{} ", read(info.marks, i));
    }
    println!("{}", junk.len());
}

fn optional(families: Option<&[u32]>) {
    let mut info = Info::new();
    if let Some(f) = families.filter(|f| f.len() > 1) {
        info = info.values(f);
    }
    let junk: Vec<u32> = vec![7; 2];
    show(&info);
    println!("{}", junk.len());
}

fn shared() -> Option<Vec<u32>> {
    Some(vec![4, 5])
}

fn bound(holder: &Holder, value: u32) {
    let own = shared();
    let many = [1u32, 2, 3];
    let mut info = Info::new();
    if let Some(ref families) = own {
        info = info.values(families);
    }
    info = info.marks(std::slice::from_ref(&holder.mark));
    show(&info);
    info = info.values(&many[..2]).marks(std::slice::from_ref(&value));
    show(&info);
}

fn main() {
    optional(Some(&[8, 9]));
    optional(None);
    bound(&Holder { mark: 6 }, 11);
}
