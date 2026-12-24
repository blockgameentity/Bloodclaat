//! `as_ptr` of a constant, a literal or a `static` that nothing writes, kept past the call.

static EMPTY: [u16; 1] = [0];
static DECIMAL: [u8; 2] = [b'.', 0];
const NAME: &[u8] = b"here\0";

struct Conv {
    empty: *const u16,
    point: *const u8,
}

fn conv() -> Conv {
    Conv { empty: EMPTY.as_ptr(), point: DECIMAL.as_ptr() }
}

fn name() -> *const u8 {
    NAME.as_ptr()
}

fn literal() -> *const u8 {
    b"there\0".as_ptr()
}

fn read(mut at: *const u8) -> String {
    let mut text = String::new();
    // SAFETY: each of these ends with a NUL.
    unsafe {
        while *at != 0 {
            text.push(*at as char);
            at = at.add(1);
        }
    }
    text
}

pub fn run() -> String {
    let (a, b) = (conv(), conv());
    // SAFETY: one element each.
    let zero = unsafe { *a.empty };
    format!("{zero} {} {} {} {} {}", read(a.point), read(name()), read(literal()), a.empty == b.empty, a.point == b.point)
}
