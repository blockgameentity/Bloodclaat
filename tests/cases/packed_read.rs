// Packed C structs read through a pointer: by `&*p` and its fields, and whole by `read_unaligned`.
#[repr(C, packed(2))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaveFormat { pub tag: u16, pub channels: u16, pub rate: u32, pub bytes: u32, pub align: u16, pub bits: u16, pub extra: u16 }
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Guid { a: u32, b: u16, c: u16, d: [u8; 8] }
#[repr(C, packed(2))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Extensible { pub format: WaveFormat, pub samples: u16, pub mask: u32, pub sub_format: Guid }
#[repr(C, packed)]
pub struct StreamDesc { kind: u32, options: u32, floats: u32, ir: *const f32, last: u8 }
#[repr(C, packed(4))]
#[derive(Clone, Copy, Debug)]
struct Message { kind: u32, context: u64, at: u32 }

fn valid(d: &StreamDesc) -> bool { d.kind == 1 && d.options < 9 }
extern "C" fn activate(desc: *const StreamDesc) -> f32 {
    if desc.is_null() { return -1.0; }
    let desc = unsafe { &*desc };
    if !valid(desc) { return -2.0; }
    let (ir, floats) = (desc.ir, desc.floats);
    unsafe { std::slice::from_raw_parts(ir, floats as usize) }.iter().sum::<f32>() + desc.last as f32
}
fn sample(format: *const WaveFormat) -> Option<(u16, u32, Option<Guid>)> {
    if format.is_null() { return None; }
    let (f, sub) = unsafe {
        let f = format.read_unaligned();
        let sub = (f.tag == 0xfffe && f.extra >= 22).then(|| (format as *const Extensible).read_unaligned().sub_format);
        (f, sub)
    };
    Some((f.channels, f.rate, sub))
}
fn pop(out: *mut Message, n: u64) { unsafe { out.write_unaligned(Message { kind: 3, context: n, at: 8 }) } }

fn main() {
    let ir = [0.5f32, 1.5, 2.0];
    let d = StreamDesc { kind: 1, options: 2, floats: 3, ir: ir.as_ptr(), last: 4 };
    let mut at = [0u8; 30];
    unsafe { at.as_mut_ptr().add(3).cast::<StreamDesc>().write_unaligned(d) };
    println!("{} {}", activate(unsafe { at.as_ptr().add(3) }.cast()), activate(std::ptr::null()));
    println!("{} {} {}", std::mem::size_of::<StreamDesc>(), std::mem::size_of::<WaveFormat>(), std::mem::size_of::<Extensible>());
    let mut bytes = [0u8; 41];
    let e = Extensible { format: WaveFormat { tag: 0xfffe, channels: 2, rate: 48000, bytes: 9, align: 4, bits: 32, extra: 22 }, samples: 32, mask: 3, sub_format: Guid { a: 1, b: 2, c: 3, d: [4; 8] } };
    unsafe { bytes.as_mut_ptr().add(1).cast::<Extensible>().write_unaligned(e) };
    println!("{bytes:?}");
    println!("{:?}", sample(unsafe { bytes.as_ptr().add(1) }.cast()));
    println!("{:?}", sample(std::ptr::null()));
    let mut room = [0u8; 17];
    pop(unsafe { room.as_mut_ptr().add(1) }.cast(), 1 << 40);
    println!("{room:?}");
}
