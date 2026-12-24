#[repr(C)]
#[derive(Clone, Copy)]
struct Placement {
    heap: u32,
    offset: u64,
    flags: [u16; 2],
}

fn words(address: u64) -> [u32; 3] {
    unsafe { (address as *const [u32; 3]).read_unaligned() }
}

fn main() {
    let mut bytes = [0u8; 64];
    for i in 0..64 {
        bytes[i] = i as u8;
    }
    let base = bytes.as_mut_ptr();
    let read = words(base as u64 + 1);
    println!("{} {} {}", read[0], read[1], read[2]);
    let p = unsafe { base.add(3).cast::<Placement>().read_unaligned() };
    println!("{} {} {} {}", p.heap, p.offset, p.flags[0], p.flags[1]);
    let half = unsafe { base.add(5).cast::<f32>().read_unaligned() };
    println!("{}", half.to_bits());
    unsafe {
        base.add(33).cast::<[u32; 2]>().write_unaligned([7, 9]);
        base.add(43).cast::<Placement>().write_unaligned(Placement { heap: 1, offset: 2, flags: [3, 4] });
        base.add(27).cast::<f32>().write_unaligned(1.5);
    }
    for b in bytes {
        print!("{b},");
    }
    println!();
}
