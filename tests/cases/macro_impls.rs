//! Impl blocks a macro writes: the bodies point at the macro and the items at its use.
use std::fmt;

macro_rules! width {
    ($name:ident, $int:ty, $tag:expr) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub struct $name(pub $int);
        impl $name {
            pub const MAX: $int = <$int>::MAX;
            pub const TAG: u32 = $tag;
            pub fn new(v: $int) -> Self { $name(v) }
            pub fn twice(self) -> $int { self.0.wrapping_mul(2) }
            pub fn empty() -> Self { $name($tag) }
        }
        impl fmt::Octal for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "octal of {}", $tag) }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}#{}", self.0, $tag) }
        }
        impl fmt::Binary for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "binary of {}", $tag) }
        }
        impl From<$int> for $name {
            fn from(v: $int) -> Self { $name(v.wrapping_add(1)) }
        }
        impl std::ops::Add for $name {
            type Output = $name;
            fn add(self, o: $name) -> $name { $name(self.0.wrapping_add(o.0)) }
        }
    };
}

width!(Small, u8, 1);
width!(Large, u32, 2);
width!(Signed, i16, 3);

macro_rules! both {
    ($($t:ty => $n:expr),*) => { $(impl Named for $t { const N: u32 = $n; fn named(&self) -> u32 { $n + 100 } })* };
}
trait Named {
    const N: u32;
    fn named(&self) -> u32;
}
both!(Small => 7, Large => 8, Signed => 9);

pub type Answer<T, E = Small> = std::result::Result<T, E>;

fn half(v: u8) -> Answer<u8> {
    if v % 2 == 0 { Ok(v / 2) } else { Err(Small::new(v)) }
}

pub fn run() -> String {
    let mut out = String::new();
    let s = Small::from(255);
    let l = Large::from(41);
    let g = Signed::from(-3);
    out.push_str(&format!("{} {} {}\n", s, l, g));
    out.push_str(&format!("{} {} {}\n", s.twice(), Large::new(5).twice(), g.twice()));
    out.push_str(&format!("{} {} {}\n", Small::MAX, Large::MAX, Signed::MAX));
    out.push_str(&format!("{} {} {}\n", Small::TAG, Large::TAG, Signed::TAG));
    out.push_str(&format!("{} {} {}\n", Small::empty() + s, Large::empty() + l, Signed::empty() + g));
    out.push_str(&format!("{} {} {}\n", s.named(), l.named(), g.named()));
    out.push_str(&format!("{} {} {}\n", Small::N, <Large as Named>::N, Signed::N));
    match half(9) {
        Ok(v) => out.push_str(&format!("{}\n", v)),
        Err(e) => out.push_str(&format!("odd {}\n", e)),
    }
    match half(8) {
        Ok(v) => out.push_str(&format!("{}\n", v)),
        Err(e) => out.push_str(&format!("odd {}\n", e)),
    }
    out
}
