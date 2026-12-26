// The exponent forms of 128-bit integers, of their own type and behind a type's own `fmt`.
use std::fmt;

struct Stamp(i128);

impl fmt::LowerExp for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::UpperExp for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

fn main() {
    for x in [0i128, 7, -1200, 377_705_116_800_000_000_000, i128::MIN, i128::MAX] {
        println!("{:e} {:E} {:.3e} {:+.0e} [{:>14.2e}] [{:<10e}]", x, x, x, x, x, x);
        println!("{:e} {:.4E}", Stamp(x), Stamp(-(x / 3)));
    }
    for x in [0u128, 1250, 1350, 99_996_000_000_000_000_000_000, u128::MAX] {
        println!("{:e} {:E} {:.1e} {:.3e} {:012.1e}", x, x, x, x, x);
    }
}
