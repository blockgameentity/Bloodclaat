#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct Desc {
    kind: u32,
    count: u32,
    span: [u64; 2],
    low: u8,
    wide: u64,
    high: u16,
}

#[repr(C)]
struct Heap {
    refs: u32,
    desc: Desc,
    start: u64,
}

fn count(this: *const Heap) -> u32 {
    unsafe { (*this).desc.count }
}

fn main() {
    let given = Desc { kind: 2, count: 3, span: [10, 20], low: 6, wide: 1 << 40, high: 9 };
    let made = Box::into_raw(Box::new(Heap { refs: 1, desc: given, start: 7 }));
    println!("{}", count(made));
    unsafe { (*made).desc.count = 9 };
    let heap = unsafe { &*made };
    println!("{} {} {}", count(made), heap.desc.kind + heap.refs, heap.desc.span[1] + heap.start);
    println!("{} {} {}", heap.desc.low, heap.desc.wide, heap.desc.high);
    println!("{}", std::mem::size_of::<Desc>());
    let copy = heap.desc;
    println!("{copy:?}");
    unsafe { (*made).desc = Desc { kind: 4, count: 5, span: [1, 2], low: 7, wide: 8, high: 1 } };
    println!("{:?} {}", unsafe { (*made).desc }, copy.count);
    drop(unsafe { Box::from_raw(made) });
}
