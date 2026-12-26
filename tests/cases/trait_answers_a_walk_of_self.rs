// A trait answers a generic walk over `Self`, as `bitflags` does with `iter_names`: what the walk copies out
// of its list is a value of its own.
pub struct Flag<B: 'static> {
    name: &'static str,
    value: B,
}

impl<B: 'static> Flag<B> {
    pub const fn new(name: &'static str, value: B) -> Self { Flag { name, value } }
    pub const fn name(&self) -> &'static str { self.name }
    pub const fn value(&self) -> &B { &self.value }
}

pub trait Bits: Copy + PartialEq + 'static {
    const EMPTY: Self;
    fn without(self, other: Self) -> Self;
    fn within(self, other: Self) -> bool;
}

impl Bits for u32 {
    const EMPTY: u32 = 0;
    fn without(self, other: u32) -> u32 { self & !other }
    fn within(self, other: u32) -> bool { self & other == self }
}

pub trait Flags: Sized + 'static {
    const FLAGS: &'static [Flag<Self>];
    type Bits: Bits;
    fn bits(&self) -> Self::Bits;
    fn from_bits(bits: Self::Bits) -> Self;
    fn iter_names(&self) -> IterNames<Self> { IterNames::new(self) }
    fn is_empty(&self) -> bool { self.bits() == Self::Bits::EMPTY }
}

pub struct IterNames<B: 'static> {
    flags: &'static [Flag<B>],
    idx: usize,
    remaining: B,
}

impl<B: Flags> IterNames<B> {
    pub(crate) fn new(flags: &B) -> Self { IterNames { flags: B::FLAGS, idx: 0, remaining: B::from_bits(flags.bits()) } }
}

impl<B: 'static> IterNames<B> {
    pub fn remaining(&self) -> &B { &self.remaining }
}

impl<B: Flags> Iterator for IterNames<B> {
    type Item = (&'static str, B);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(flag) = self.flags.get(self.idx) {
            if self.remaining.is_empty() {
                return None;
            }
            self.idx += 1;
            if flag.name().is_empty() {
                continue;
            }
            let bits = flag.value().bits();
            if bits.within(self.remaining.bits()) {
                self.remaining = B::from_bits(self.remaining.bits().without(bits));
                return Some((flag.name(), B::from_bits(bits)));
            }
        }
        None
    }
}

pub struct Mode(u32);

impl Flags for Mode {
    const FLAGS: &'static [Flag<Mode>] = &[Flag::new("READ", Mode(1)), Flag::new("", Mode(2)), Flag::new("BOTH", Mode(12)), Flag::new("RUN", Mode(16))];
    type Bits = u32;
    fn bits(&self) -> u32 { self.0 }
    fn from_bits(bits: u32) -> Mode { Mode(bits) }
}

pub fn run() -> String {
    let mut out = String::new();
    for mode in [Mode(0), Mode(1), Mode(7), Mode(31)] {
        let mut left = mode.iter_names();
        while let Some((name, one)) = left.next() {
            out += &format!("{name} {} left {}, ", one.bits(), left.remaining().bits());
        }
        let names: Vec<&str> = mode.iter_names().map(|(name, _)| name).collect();
        out += &format!("{names:?} {}\n", left.remaining().bits());
    }
    out
}
