//! A `match` on a number in a struct whose last arm takes the number itself into another struct, as h2's `Reason`.
use std::fmt;

#[derive(PartialEq, Eq, Clone, Copy)]
pub struct Reason(u32);

struct Hex(u32);

impl fmt::Debug for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.0, f)
    }
}

impl fmt::Debug for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.0 {
            0 => "NO_ERROR",
            1 => "PROTOCOL_ERROR",
            other => return f.debug_tuple("Reason").field(&Hex(other)).finish(),
        };
        f.write_str(name)
    }
}

fn main() {
    println!("{:?} {:?} {:?}", Reason(0), Reason(1), Reason(700));
}
