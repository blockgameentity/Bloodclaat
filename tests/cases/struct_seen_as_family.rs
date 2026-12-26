// A lent sockaddr_storage read as the struct its family says it is.
#[repr(C)] struct Storage { family: u16, pad: [u8; 6], align: u64, rest: [u64; 2] }
#[repr(C)] struct In4 { family: u16, port: u16, addr: u32, zero: [u8; 8] }
fn from(s: &Storage) -> Option<(u16, u32)> {
    if s.family != 2 { return None; }
    let sin = unsafe { &*(s as *const _ as *const In4) };
    Some((u16::from_be(sin.port), sin.addr))
}
fn main() {
    let s = Storage { family: 2, pad: [0x1f, 0x90, 1, 2, 3, 4], align: 0, rest: [0; 2] };
    println!("{:?}", from(&s));
}
