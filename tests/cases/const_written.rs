//! A const argument written with underscores or in another base in a type, and computed in a body:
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
}

fn thousand(m: Mem<1000>) -> u64 {
    m.value + 1
}

pub fn run() {
    let d = Data { threshold: Mem::new(), hex: Mem::new(), suffixed: Mem::new(), wide: Mem::new() };
    println!("{} {}", thousand(d.threshold), thousand(d.hex));
    println!("{} {}", thousand(d.suffixed), d.wide.value);
}

fn main() {
    run();
}
