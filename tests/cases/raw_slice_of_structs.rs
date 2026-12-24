#[repr(C)]
#[derive(Clone, Copy)]
struct Entry {
    begin: u32,
    end: u32,
    data: u32,
}

fn span(entries: usize, count: usize) -> (u32, u32) {
    let list = unsafe { std::slice::from_raw_parts(entries as *const Entry, count) };
    let start = list.iter().map(|f| f.begin).min().unwrap_or(0);
    let end = list.iter().map(|f| f.end).max().unwrap_or(0);
    (start, end)
}

fn find(entries: usize, count: usize, pc: u32) -> Option<u32> {
    let list = unsafe { std::slice::from_raw_parts(entries as *const Entry, count) };
    let at = list.partition_point(|f| f.begin <= pc);
    if at == 0 {
        return None;
    }
    let f = &list[at - 1];
    (f.end > pc).then_some(f.data)
}

fn main() {
    let layout = std::alloc::Layout::from_size_align(12 * 3, 4).unwrap();
    let at = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Entry;
    for i in 0..3u32 {
        unsafe { *at.add(i as usize) = Entry { begin: 10 + i * 10, end: 15 + i * 10, data: 7 * i } };
    }
    let (a, b) = span(at as usize, 3);
    println!("{a} {b}");
    for pc in [5, 12, 17, 31, 40] {
        println!("{:?}", find(at as usize, 3, pc));
    }
    println!("{:?}", span(at as usize, 0));
    unsafe { std::alloc::dealloc(at as *mut u8, layout) };
}
