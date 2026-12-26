// Const arguments that are negative, past 64 bits, or a constant of another module.
mod bounds {
    pub const LOW: i32 = -999_999;
    pub const HIGH: i32 = 999_999;
}

use bounds::{HIGH, LOW};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ranged<const MIN: i32, const MAX: i32>(i32);

impl<const MIN: i32, const MAX: i32> Ranged<MIN, MAX> {
    fn new(value: i32) -> Option<Self> {
        if value < MIN || value > MAX { None } else { Some(Self(value)) }
    }

    fn above_least(self) -> i32 {
        self.0 - MIN
    }

    fn least() -> i32 {
        MIN.abs()
    }
}

#[derive(Clone, Copy)]
struct Wide<const MIN: i128, const MAX: i128>(i128);

impl<const MIN: i128, const MAX: i128> Wide<MIN, MAX> {
    fn room(self) -> i128 {
        MAX - self.0 + MIN
    }
}

struct Parsed {
    year: Ranged<{ LOW }, { HIGH }>,
    offset: Option<Ranged<-25, 25>>,
    nanos: Wide<-377705116800000000000, 253402300799999999999>,
}

fn main() {
    let p = Parsed { year: Ranged(2026), offset: Ranged::new(-5), nanos: Wide(1) };
    println!("{} {:?} {}", p.year.above_least(), p.offset, p.nanos.room());
    println!("{} {:?}", p.offset.map_or(0, |o| o.above_least()), Ranged::<-25, 25>::new(-26));
    println!("{}", Ranged::<-25, 25>::least());
}
