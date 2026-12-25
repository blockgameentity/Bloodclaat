//! The fields of a packed struct behind a raw pointer, read and written by their addresses, and the
//! address of a static that a `const fn` makes.

#[repr(C, packed)]
struct Contexts {
    tag: u8,
    counts: [u32; 2],
    wide: u64,
}

type Iid = [u8; 4];

const fn guid(a: u8) -> Iid {
    [a, a + 1, a + 2, a + 3]
}

static IID: Iid = guid(5);

fn bump(contexts: *mut Contexts) -> u32 {
    // SAFETY: the caller's struct; packed fields are copied out and in.
    unsafe {
        let counts = std::ptr::addr_of!((*contexts).counts).read_unaligned();
        let wide = std::ptr::addr_of!((*contexts).wide).read_unaligned();
        std::ptr::addr_of_mut!((*contexts).counts).write_unaligned([counts[1], counts[0]]);
        std::ptr::addr_of_mut!((*contexts).wide).write_unaligned(wide + 1);
        counts[0] + wide as u32
    }
}

pub fn run() -> String {
    let mut bytes = [0u8; 17];
    bytes[1] = 3;
    bytes[5] = 4;
    bytes[9] = 40;
    let first = bump(bytes.as_mut_ptr().cast());
    let second = bump(bytes.as_mut_ptr().cast());
    let address = (&raw const IID) as usize;
    // SAFETY: the address of a static of four bytes.
    let third = unsafe { *(address as *const u8).add(2) };
    format!("{first} {second} {third} {:?}", bytes)
}
