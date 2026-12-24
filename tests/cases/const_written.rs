//! A const argument written with underscores, in another base or as arithmetic in a type, and
//! computed in a body:
//! one type either way, as `zmij`'s `AArch64Mem<1_000_000_000_000_000>` is.

struct Mem<const V: u64> {
    value: u64,
}

impl<const V: u64> Mem<V> {
    fn new() -> Self {
        Mem { value: V }
    }
}

struct Data {
    threshold: Mem<1_000>,
    hex: Mem<0x3e8>,
    suffixed: Mem<1_000_u64>,
    wide: Mem<1_000_000_000_000_000>,
    shifted: Mem<{ (1 << 63) + 6 }>,
    summed: Mem<{ 10 * 10 * 10 }>,
    mixed: Mem<{ 0x3e0 | 2 + 6 }>,
}

fn thousand(m: Mem<1000>) -> u64 {
    m.value + 1
}

pub fn run() {
    let d = Data { threshold: Mem::new(), hex: Mem::new(), suffixed: Mem::new(), wide: Mem::new(), shifted: Mem::new(), summed: Mem::new(), mixed: Mem::new() };
    println!("{} {}", thousand(d.threshold), thousand(d.hex));
    println!("{} {}", thousand(d.suffixed), d.wide.value);
    println!("{} {} {}", thousand(d.summed), thousand(d.mixed), d.shifted.value);
}

fn main() {
    run();
}
