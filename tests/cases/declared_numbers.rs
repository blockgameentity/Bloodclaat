// A variant's declared number, cast, and a raw pointer in zeroed memory.
#[derive(Clone, Copy)]
#[repr(u32)]
enum Command {
    Global = 1,
    Expedited = 1 << 3,
}

struct Flags(u32);

impl Flags {
    const GLOBAL: Flags = Flags(Command::Global as _);
    const EXPEDITED: Flags = Flags(Command::Expedited as _);
}

#[repr(C)]
struct Held {
    at: *mut u8,
    len: usize,
}

fn main() {
    println!("{} {}", Flags::GLOBAL.0, Flags::EXPEDITED.0);
    println!("{}", Command::Expedited as u32 + 1);
    let held: Held = unsafe { std::mem::zeroed() };
    println!("{} {}", held.at.is_null(), held.len);
}
