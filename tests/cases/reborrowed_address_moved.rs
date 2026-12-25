//! A pointer that is assigned again after a reference was made from it is not what the address of
//! that reference's place is, so this stays a gap.
//@ gap: expression: RawBorrow
type Iid = [u8; 16];

fn is(p: *const Iid) -> bool {
    unsafe { p.read()[0] == 3 }
}

fn moved(mut p: *const Iid, other: *const Iid) -> bool {
    let iid = unsafe { &*p };
    p = other;
    is(&raw const *iid) && !is(p)
}

static FIRST: Iid = [3; 16];
static SECOND: Iid = [4; 16];

fn main() {
    println!("{}", moved(&raw const FIRST, &raw const SECOND));
}
