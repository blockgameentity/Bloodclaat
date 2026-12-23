use std::ffi::c_void;
use std::marker::PhantomData;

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Info<'a> {
    pub kind: i32,
    pub next: *const u8,
    pub size: u64,
    pub extent: Extent,
    pub handle: Handle,
    pub words: [u16; 3],
    pub on: bool,
    pub marker: PhantomData<&'a ()>,
}

fn blank<'a>() -> Info<'a> {
    Info { kind: 0, next: std::ptr::null(), size: 0, extent: Extent { width: 0, height: 0 }, handle: Handle(0), words: [0; 3], on: false, marker: PhantomData }
}

fn show(name: &str, i: &Info) {
    println!("{name}: {} {} {}x{} {} {:?} {}", i.kind, i.size, i.extent.width, i.extent.height, i.handle.0, i.words, i.on);
}

fn copy(to: &mut Info, from: &Info) {
    unsafe {
        memcpy(to as *mut Info as *mut c_void, from as *const Info as *const c_void, std::mem::size_of::<Info>());
    }
}

struct Holder<'a> {
    info: Info<'a>,
}

type Copying = unsafe extern "C" fn(*mut Extent, *const Extent, usize) -> *mut c_void;

unsafe extern "C" {
    #[link_name = "memmove"]
    fn move_extent(to: *mut Extent, from: *const Extent, n: usize) -> *mut c_void;
}

fn main() {
    let mut a = blank();
    a.kind = 7;
    a.size = 1 << 40;
    a.extent = Extent { width: 640, height: 480 };
    a.handle = Handle(99);
    a.words = [1, 2, 3];
    a.on = true;
    let mut b = blank();
    copy(&mut b, &a);
    show("copied", &b);
    let Info { kind, marker: _, .. } = b;
    println!("{kind}");

    let mut held = Holder { info: blank() };
    copy(&mut held.info, &b);
    show("held", &held.info);

    let call: Copying = move_extent;
    let mut e = Extent { width: 1, height: 2 };
    unsafe {
        call(&mut e, &a.extent, 8);
    }
    println!("{}x{}", e.width, e.height);
    unsafe {
        move_extent(&mut a.extent, &Extent { width: 3, height: 4 }, 8);
    }
    println!("{}x{}", a.extent.width, a.extent.height);
}
