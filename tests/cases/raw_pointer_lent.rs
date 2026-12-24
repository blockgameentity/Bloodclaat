#[repr(C)]
struct Record {
    code: u32,
    flags: u32,
    information: [u64; 4],
}

#[repr(C)]
struct Holder {
    record: Record,
    count: u64,
}

fn mark(record: &mut Record, by: u32) -> u64 {
    record.code += by;
    record.information[1] = record.code as u64 * 2;
    record.information[1]
}

fn both(record: &mut Record, count: &mut u64) {
    record.flags += 1;
    *count += 10;
}

fn run(at: *mut Holder, record_at: usize) -> u64 {
    let first = mark(unsafe { &mut (*at).record }, 3);
    let record = unsafe { &mut *(record_at as *mut Record) };
    record.flags = 5;
    let second = mark(record, 4);
    both(record, unsafe { &mut *(&raw mut (*at).count) });
    record.information[2] = first + second;
    record.information[2]
}

fn main() {
    let layout = std::alloc::Layout::new::<Holder>();
    let at = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Holder;
    println!("{}", run(at, at as usize));
    unsafe {
        let r = &*at;
        println!("{} {} {}", r.record.code, r.record.flags, r.count);
        println!("{} {}", r.record.information[1], r.record.information[2]);
        std::alloc::dealloc(at as *mut u8, layout);
    }
}
