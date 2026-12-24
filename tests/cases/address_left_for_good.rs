// A list whose address is taken and that is then forgotten, or leaked and used for its address
// alone: it is not freed.
fn flat(parts: &[&[u16]]) -> *mut u16 {
    let mut flat: Vec<u16> = Vec::with_capacity(8);
    for part in parts {
        flat.extend_from_slice(part);
    }
    flat.push(0);
    let pointer = flat.as_mut_ptr();
    std::mem::forget(flat);
    pointer
}

fn line(text: &str) -> usize {
    let leaked: &'static mut [u8] = Box::leak(text.bytes().chain([0]).collect::<Box<[u8]>>());
    leaked.as_mut_ptr() as usize
}

fn main() {
    chained();
    unsafe { println!("{} {}", *once(), *once().add(1)) };
    let block = flat(&[&[1, 2], &[3]]);
    let text = line("ab") as *mut u8;
    let junk = vec![7u16; 6];
    unsafe {
        *block.add(1) = 9;
        println!("{} {} {} {}", *block, *block.add(1), *block.add(2), junk.len());
        println!("{} {} {}", *text, *text.add(1), *text.add(2));
    }
}

// A list leaked where its address is asked.
struct Text {
    units: *mut u16,
    zeros: *mut u16,
}

fn unicode(text: &str) -> Text {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    Text { units: wide.leak().as_mut_ptr(), zeros: Box::leak(Box::new([0u16; 2])).as_mut_ptr() }
}

fn chained() {
    let text = unicode("hi");
    unsafe {
        *text.zeros = 7;
        println!("{} {} {} {}", *text.units, *text.units.add(1), *text.units.add(2), *text.zeros);
    }
}

// One a closure makes and leaks, as a `OnceLock` keeps a line made once.
static ONCE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn once() -> *const u16 {
    *ONCE.get_or_init(|| {
        let leaked: &'static mut [u16] =
            Box::leak("ok".encode_utf16().chain([0]).collect::<Box<[u16]>>());
        leaked.as_mut_ptr() as usize
    }) as *const u16
}
