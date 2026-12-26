// A walk over a table that lends its flags, whose step makes flags of the type parameter and changes
// what is left; and a reader that gathers them into one.
pub struct Flag<B> {
    name: &'static str,
    value: B,
}

pub trait Bits: Clone + Copy + PartialEq + 'static {
    const EMPTY: Self;
    fn both(self, other: Self) -> Self;
    fn joined(self, other: Self) -> Self;
    fn without(self, other: Self) -> Self;
    fn read(text: &str) -> Option<Self>;
}

impl Bits for u8 {
    const EMPTY: u8 = 0;
    fn both(self, other: u8) -> u8 { self & other }
    fn joined(self, other: u8) -> u8 { self | other }
    fn without(self, other: u8) -> u8 { self & !other }
    fn read(text: &str) -> Option<u8> { u8::from_str_radix(text, 16).ok() }
}

pub trait Flags: Sized + 'static {
    const FLAGS: &'static [Flag<Self>];
    type Bits: Bits;
    fn bits(&self) -> Self::Bits;
    fn from_bits_retain(bits: Self::Bits) -> Self;
    fn empty() -> Self { Self::from_bits_retain(Self::Bits::EMPTY) }
    fn is_empty(&self) -> bool { self.bits() == Self::Bits::EMPTY }
    fn contains(&self, other: Self) -> bool { self.bits().both(other.bits()) == other.bits() }
    fn intersects(&self, other: Self) -> bool { self.bits().both(other.bits()) != Self::Bits::EMPTY }
    fn insert(&mut self, other: Self) { *self = Self::from_bits_retain(self.bits().joined(other.bits())); }
    fn remove(&mut self, other: Self) { *self = Self::from_bits_retain(self.bits().without(other.bits())); }
    fn from_name(name: &str) -> Option<Self> {
        for flag in Self::FLAGS {
            if flag.name == name {
                return Some(Self::from_bits_retain(flag.value.bits()));
            }
        }
        None
    }
}

pub struct IterNames<B: 'static> {
    flags: &'static [Flag<B>],
    idx: usize,
    source: B,
    remaining: B,
}

impl<B: Flags> IterNames<B> {
    pub fn new(flags: &B) -> Self {
        IterNames { flags: B::FLAGS, idx: 0, source: B::from_bits_retain(flags.bits()), remaining: B::from_bits_retain(flags.bits()) }
    }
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
            if flag.name.is_empty() {
                continue;
            }
            let bits = flag.value.bits();
            if self.source.contains(B::from_bits_retain(bits)) && self.remaining.intersects(B::from_bits_retain(bits)) {
                self.remaining.remove(B::from_bits_retain(bits));
                return Some((flag.name, B::from_bits_retain(bits)));
            }
        }
        None
    }
}

pub fn from_str<B: Flags>(input: &str) -> Result<B, String> {
    let mut parsed = B::empty();
    if input.trim().is_empty() {
        return Ok(parsed);
    }
    for flag in input.split('|') {
        let flag = flag.trim();
        if flag.is_empty() {
            return Err("empty flag".to_string());
        }
        let one = if let Some(hex) = flag.strip_prefix("0x") {
            let bits = <B::Bits>::read(hex).ok_or_else(|| format!("bad hex {hex}"))?;
            B::from_bits_retain(bits)
        } else {
            B::from_name(flag).ok_or_else(|| format!("no flag {flag}"))?
        };
        parsed.insert(one);
    }
    Ok(parsed)
}

pub struct Style(u8);

impl Flags for Style {
    const FLAGS: &'static [Flag<Style>] = &[Flag { name: "BOLD", value: Style(1) }, Flag { name: "", value: Style(8) }, Flag { name: "DIM", value: Style(2) }, Flag { name: "BOTH", value: Style(3) }];
    type Bits = u8;
    fn bits(&self) -> u8 { self.0 }
    fn from_bits_retain(bits: u8) -> Self { Style(bits) }
}

pub fn run() -> String {
    let mut out = String::new();
    for text in ["BOLD|DIM", "0x0a", "DIM | 0x10", "", "BOLD||DIM", "0xzz", "ITALIC"] {
        match from_str::<Style>(text) {
            Ok(style) => {
                let mut names = IterNames::new(&style);
                while let Some((name, one)) = names.next() {
                    out.push_str(&format!("{name}={} ", one.0));
                }
                out.push_str(&format!("left {} of {}\n", names.remaining().0, style.0));
            }
            Err(why) => out.push_str(&format!("{why}\n")),
        }
    }
    out
}
