use std::fmt;

#[derive(Clone, Copy)]
struct Plain(u64);

#[derive(Clone, Copy)]
struct Dispatchable(*mut u8);

impl fmt::Pointer for Plain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:x}", self.0)
    }
}

impl fmt::Pointer for Dispatchable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.0, f)
    }
}

pub fn run() -> String {
    let a = Plain(0xbeef);
    let b = Dispatchable(std::ptr::null_mut());
    let c = Dispatchable(0x10 as *mut u8);
    let p = 0x1234 as *const u32;
    let mut out = format!("{a:p} {b:p} {c:p}\n");
    out.push_str(&format!("{p:p}|{p:#p}|{p:20p}|{p:<12p}|\n"));
    out
}

fn main() {
    print!("{}", run());
}
