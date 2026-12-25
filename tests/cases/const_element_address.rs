//! The address of one element of a constant list of byte arrays, as of an interface id, read
//! through the pointer by the function that is handed it.
type Iid = [u8; 16];

const fn id(n: u8) -> Iid {
    let mut out = [0; 16];
    out[0] = n;
    out[15] = 255 - n;
    out
}

const IIDS: [Iid; 3] = [id(1), id(2), id(3)];

fn read(iid: *const Iid) -> (u8, u8) {
    let v = unsafe { iid.read() };
    (v[0], v[15])
}

#[inline(never)]
fn second() -> *const Iid {
    &IIDS[1]
}

fn main() {
    println!("{:?} {:?}", read(&IIDS[0]), read(&IIDS[2]));
    println!("{:?} {:?}", read(second()), read(second()));
}
