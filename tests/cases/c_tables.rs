use std::ffi::c_void;

struct Table {
    add: unsafe extern "system" fn(u32, u32) -> u32,
    next: unsafe extern "C" fn(u32) -> u32,
}

unsafe extern "system" fn real_add(a: u32, b: u32) -> u32 {
    a + b
}

fn load(find: &mut dyn FnMut(u32) -> *const c_void) -> Table {
    Table {
        add: unsafe {
            unsafe extern "system" fn missing(_a: u32, _b: u32) -> u32 {
                99
            }
            let val = find(0);
            if val.is_null() { missing } else { core::mem::transmute(val) }
        },
        next: unsafe {
            unsafe extern "C" fn missing(a: u32) -> u32 {
                a + 100
            }
            let val = find(1);
            if val.is_null() { missing } else { core::mem::transmute(val) }
        },
    }
}

fn raw(f: Option<unsafe extern "system" fn(u32, u32) -> u32>) -> *const c_void {
    unsafe { core::mem::transmute(f) }
}

pub fn run() -> String {
    let t = load(&mut |_| core::ptr::null());
    let mut out = unsafe { format!("{} {}\n", (t.add)(1, 2), (t.next)(3)) };
    let p = raw(Some(real_add));
    let u = load(&mut |i| if i == 0 { p } else { core::ptr::null() });
    out += &unsafe { format!("{} {}\n", (u.add)(1, 2), (u.next)(3)) };
    out += &format!("{}\n", raw(None).is_null());
    out += &handles_run();
    let back: Option<unsafe extern "system" fn(u32, u32) -> u32> = unsafe { core::mem::transmute(p) };
    let none: Option<unsafe extern "system" fn(u32, u32) -> u32> = unsafe { core::mem::transmute(core::ptr::null::<c_void>()) };
    if let Some(f) = back {
        out += &format!("{} {}\n", unsafe { f(20, 22) }, none.is_none());
    }
    out
}

mod handles {
    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub struct Buffer(u64);

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub struct Device(*mut u8);

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub struct Code {
        raw: i32,
    }

    pub struct Fns {
        pub size: unsafe extern "system" fn(Device, Buffer) -> Code,
        pub handle: unsafe extern "system" fn(u64) -> Device,
    }

    unsafe extern "system" fn size(d: Device, b: Buffer) -> Code {
        Code { raw: (b.0 as i32) - (d.0 as usize as i32) }
    }

    pub fn fns() -> Fns {
        unsafe extern "system" fn handle(x: u64) -> Device {
            Device(x as usize as *mut u8)
        }
        Fns { size, handle }
    }

    pub fn use_them() -> String {
        let f = fns();
        let d = unsafe { (f.handle)(7) };
        let c = unsafe { (f.size)(d, Buffer(50)) };
        format!("{} {}\n", c.raw, d.0 as usize)
    }
}

pub fn handles_run() -> String {
    handles::use_them()
}
