// A struct of C that is boxed, handed on as a pointer, written through it and boxed again.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct Part { x: u16, y: u64 }
#[repr(C)]
#[derive(Debug)]
struct Whole { tag: u8, part: Part, next: *mut Whole }

fn make(tag: u8, next: *mut Whole) -> *mut Whole {
    Box::into_raw(Box::new(Whole { tag, part: Part { x: tag as u16 * 3, y: 1 << tag }, next }))
}

unsafe fn walk(mut at: *mut Whole) -> u64 {
    let mut sum = 0;
    while !at.is_null() {
        unsafe {
            (*at).part.y += 1;
            sum += (*at).part.y;
            at = (*at).next;
        }
    }
    sum
}

unsafe fn free(mut at: *mut Whole) -> Vec<(u8, Part)> {
    let mut out = Vec::new();
    while !at.is_null() {
        let held = unsafe { Box::from_raw(at) };
        out.push((held.tag, held.part));
        at = held.next;
    }
    out
}

fn main() {
    let last = make(1, std::ptr::null_mut());
    let first = make(5, make(3, last));
    unsafe {
        println!("{}", walk(first));
        (*last).tag = 9;
        println!("{}", walk(first));
        for (tag, part) in free(first) { println!("{tag} {part:?}"); }
    }
}
