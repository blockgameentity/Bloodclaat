// `Binary`, `LowerHex` and `Pointer` impls that read an atomic, which needs effects.

use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

struct Flags {
    bits: AtomicU32,
}

impl fmt::Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Binary::fmt(&self.bits.load(Ordering::Relaxed), f)
    }
}

impl fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:x}!", self.bits.load(Ordering::Relaxed))
    }
}

impl fmt::Pointer for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.bits.load(Ordering::Relaxed))
    }
}

pub fn run() -> String {
    let flags = Flags { bits: AtomicU32::new(10) };
    let first = format!("{:b} {:#010b} {:x} {:p}", flags, flags, flags, flags);
    flags.bits.fetch_add(3, Ordering::Relaxed);
    format!("{first}\n{:>8b}|{:x}|{:p}\n", flags, flags, flags)
}
