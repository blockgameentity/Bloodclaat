// An `Option<&T>` that a function only takes the address of, as a Vulkan query chains a struct
// onto its `p_next`: C reads the caller's struct there.
#[repr(C)]
#[derive(Clone, Copy)]
struct Mode { kind: u32, value: u32 }

#[repr(C)]
#[derive(Clone, Copy)]
struct Base { kind: u32, next: *const u8 }

unsafe extern "C" {
    fn memcpy(to: *mut u8, from: *const u8, n: usize) -> *mut u8;
}

fn read_value(next: *const u8) -> u32 {
    let mut out = [0u8; 4];
    if next.is_null() {
        return 0;
    }
    unsafe { memcpy(out.as_mut_ptr(), next.add(4), 4) };
    u32::from_le_bytes(out)
}

fn info(mode: Option<&Mode>) -> Base {
    let mut base = Base { kind: 1, next: std::ptr::null() };
    if let Some(mode) = mode {
        base.next = std::ptr::from_ref(mode).cast();
    }
    base
}

fn main() {
    let which = Mode { kind: 2, value: 7 };
    let query = info(Some(&which));
    let none = info(None);
    println!("{} {}", read_value(query.next), read_value(none.next));
}
