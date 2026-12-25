//! Handlers of several kinds behind one pointer to the struct they begin with, called through a
//! table, each reading the fields of its own kind.

#[repr(C)]
struct Handler {
    decode: unsafe fn(*const Handler, &mut Vec<String>),
    has_modrm: bool,
}

#[repr(C)]
struct Register {
    base: Handler,
    register: u32,
    code: u64,
}

#[repr(C)]
struct Immediate {
    base: Handler,
    values: [u64; 2],
}

unsafe fn register(this: *const Handler, out: &mut Vec<String>) {
    let this = unsafe { &*(this as *const Register) };
    out.push(format!("{} {} {}", this.code, this.register, this.base.has_modrm));
}

unsafe fn immediate(this: *const Handler, out: &mut Vec<String>) {
    let this = unsafe { &*(this as *const Immediate) };
    out.push(format!("{:?} {}", this.values, this.base.has_modrm));
}

fn table() -> Vec<*const Handler> {
    let a = Box::into_raw(Box::new(Register { base: Handler { decode: register, has_modrm: false }, register: 7, code: 90 })) as *const Handler;
    let b = Box::into_raw(Box::new(Immediate { base: Handler { decode: immediate, has_modrm: true }, values: [3, 4] })) as *const Handler;
    vec![a, b]
}

pub fn run() -> String {
    let mut out = Vec::new();
    for handler in table() {
        unsafe { ((*handler).decode)(handler, &mut out) };
    }
    out.join("; ")
}
