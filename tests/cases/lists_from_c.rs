//! Slices of C structs and arrays made from the address C gives, read in the ways a graphics API does.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Sampler {
    words: [u32; 3],
}

unsafe fn read_rects(count: u32, rects: *const Rect) -> Vec<[i32; 4]> {
    if count == 0 || rects.is_null() {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(rects, count as usize) }
        .iter()
        .map(|r| [r.left, r.top, r.right, r.bottom])
        .collect()
}

fn widest<'a>(all: impl Iterator<Item = &'a Rect>) -> i32 {
    all.map(|r| r.right - r.left).max().unwrap_or(-1)
}

unsafe fn or_empty(count: u32, rects: *const Rect) -> i32 {
    let rects = if rects.is_null() {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(rects, count as usize) }
    };
    widest(rects.iter())
}

unsafe fn samplers(n: usize, at: *const u8) -> Vec<u8> {
    let mut out = Vec::new();
    let all = if n == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(at.cast::<Sampler>(), n) }
    };
    for (i, s) in all.iter().enumerate() {
        out.push(i as u8);
        for w in s.words {
            out.extend_from_slice(&w.to_le_bytes());
        }
    }
    out
}

unsafe fn kept(count: usize, rects: *const Rect) -> Vec<Rect> {
    if count == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(rects, count) }.to_vec()
    }
}

unsafe fn views(count: u32, views: *const [f32; 6]) -> Box<[[f32; 6]]> {
    let all = unsafe { std::slice::from_raw_parts(views, count as usize) };
    println!("{} views, the first {:?}", all.len(), all.first());
    all.into()
}

#[repr(C)]
struct Room {
    size: u64,
    align: u64,
}

unsafe fn room(out: *mut Room, count: u32, rects: *const Rect) -> *mut Room {
    let rects = if rects.is_null() {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(rects, count as usize) }
    };
    unsafe {
        out.write(Room {
            size: widest(rects.iter()) as u64,
            align: rects.len() as u64,
        })
    };
    out
}

/// Memory of C's that holds `items`.
fn sent<T: Copy>(items: &[T]) -> *const T {
    let layout = std::alloc::Layout::from_size_align(items.len() * size_of::<T>(), 8).unwrap();
    unsafe {
        let at = std::alloc::alloc(layout) as *mut T;
        for (i, item) in items.iter().enumerate() {
            at.add(i).write(*item);
        }
        at
    }
}

fn main() {
    unsafe {
        let rects = sent(&[
            Rect {
                left: 1,
                top: 2,
                right: 3,
                bottom: 4,
            },
            Rect {
                left: -5,
                top: 0,
                right: 9,
                bottom: 1,
            },
        ]);
        let words = sent(&[1u32, 2, 3, 4, 5, 0x01020304]);
        let seen = sent(&[[0.5f32; 6], [1.5; 6]]);
        println!(
            "{:?} {:?}",
            read_rects(2, rects),
            read_rects(1, std::ptr::null())
        );
        println!("{} {}", or_empty(2, rects), or_empty(3, std::ptr::null()));
        println!(
            "{:?} {:?}",
            samplers(2, words.cast()),
            samplers(0, std::ptr::null())
        );
        println!("{:?} {}", kept(2, rects), kept(0, std::ptr::null()).len());
        println!("{:?}", views(2, seen));
        let out = std::alloc::alloc(std::alloc::Layout::new::<Room>()) as *mut Room;
        let made = room(out, 2, rects);
        println!("{} {} {}", made == out, (*made).size, (*made).align);
    }
}
