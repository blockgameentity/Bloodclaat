//! The names of the flags a value holds, as `bitflags` walks them: a struct that keeps a value of
//! an associated type, and a `next` that answers what a list of the type lends.
trait Flags: Sized + 'static {
    type Bits: Copy + PartialEq + std::fmt::Debug;
    const FLAGS: &'static [Flag<Self>];
    fn bits(&self) -> Self::Bits;
    fn from_bits(bits: Self::Bits) -> Self;
}

struct Flag<B> {
    name: &'static str,
    value: B,
}

impl<B> Flag<B> {
    fn name(&self) -> &'static str {
        self.name
    }

    fn value(&self) -> &B {
        &self.value
    }
}

struct Names<B: 'static> {
    flags: &'static [Flag<B>],
    idx: usize,
}

impl<B: Flags> Iterator for Names<B> {
    type Item = (&'static str, B);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(flag) = self.flags.get(self.idx) {
            self.idx += 1;
            if flag.name().is_empty() {
                continue;
            }
            return Some((flag.name(), B::from_bits(flag.value().bits())));
        }
        None
    }
}

struct EqualNames<T: Flags> {
    inner: Names<T>,
    bits: T::Bits,
}

impl<T: Flags> EqualNames<T> {
    fn new(value: &T) -> Self {
        EqualNames { inner: Names { flags: T::FLAGS, idx: 0 }, bits: value.bits() }
    }
}

impl<T: Flags> Iterator for EqualNames<T> {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        for (n, f) in self.inner.by_ref() {
            if f.bits() == self.bits {
                return Some(n);
            }
        }
        None
    }
}

struct Small(u8);

impl Flags for Small {
    type Bits = u8;
    const FLAGS: &'static [Flag<Small>] = &[
        Flag { name: "A", value: Small(1) },
        Flag { name: "", value: Small(2) },
        Flag { name: "B", value: Small(4) },
        Flag { name: "ALSO_A", value: Small(1) },
    ];
    fn bits(&self) -> u8 {
        self.0
    }
    fn from_bits(bits: u8) -> Small {
        Small(bits)
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for (name, flag) in (Names::<Small> { flags: Small::FLAGS, idx: 0 }) {
        out.push_str(&format!("{name}={} ", flag.bits()));
    }
    let same: Vec<&str> = EqualNames::new(&Small(1)).collect();
    out.push_str(&format!("{same:?}"));
    out
}
