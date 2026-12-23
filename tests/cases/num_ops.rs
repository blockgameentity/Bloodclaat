//! Operator traits on the crate's own types, char methods, fallible conversions and `debug_assert`.
use std::ops::{Add, AddAssign, BitAnd, BitOr, BitOrAssign, BitXor, Mul, Neg, Not, Shl, Shr, Sub, SubAssign};

#[derive(Clone, Copy)]
struct V {
    x: i32,
    y: i32,
}

impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V { x: self.x.wrapping_add(o.x), y: self.y.wrapping_add(o.y) }
    }
}
impl<'a> Add<&'a V> for &'a V {
    type Output = V;
    fn add(self, o: &'a V) -> V {
        V { x: self.x + o.x + 100, y: self.y + o.y + 100 }
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V { x: self.x - o.x, y: self.y - o.y }
    }
}
impl Mul<i32> for V {
    type Output = V;
    fn mul(self, k: i32) -> V {
        V { x: self.x * k, y: self.y * k }
    }
}
impl Mul for V {
    type Output = i32;
    fn mul(self, o: V) -> i32 {
        self.x * o.x + self.y * o.y
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        V { x: -self.x, y: -self.y }
    }
}
impl AddAssign for V {
    fn add_assign(&mut self, o: V) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl SubAssign<i32> for V {
    fn sub_assign(&mut self, k: i32) {
        self.x -= k;
        self.y -= k;
    }
}

#[derive(Clone, Copy)]
struct Flags(u32);

macro_rules! bits {
    ($t:ident) => {
        impl BitOr for $t {
            type Output = $t;
            fn bitor(self, o: $t) -> $t {
                $t(self.0 | o.0)
            }
        }
        impl BitAnd for $t {
            type Output = $t;
            fn bitand(self, o: $t) -> $t {
                $t(self.0 & o.0)
            }
        }
        impl BitXor for $t {
            type Output = $t;
            fn bitxor(self, o: $t) -> $t {
                $t(self.0 ^ o.0)
            }
        }
        impl Not for $t {
            type Output = $t;
            fn not(self) -> $t {
                $t(!self.0)
            }
        }
        impl BitOrAssign for $t {
            fn bitor_assign(&mut self, o: $t) {
                self.0 |= o.0;
            }
        }
    };
}

#[derive(Clone, Copy)]
struct Mask(u8);

bits!(Flags);
bits!(Mask);

impl Shl<u32> for Flags {
    type Output = Flags;
    fn shl(self, n: u32) -> Flags {
        Flags(self.0 << n)
    }
}
impl Shr<u32> for Flags {
    type Output = Flags;
    fn shr(self, n: u32) -> Flags {
        Flags(self.0 >> n)
    }
}

fn operators(out: &mut String) {
    let a = V { x: 3, y: -4 };
    let b = V { x: 10, y: 20 };
    let mut c = a + b - a * 3;
    let d = &a + &b;
    c += d;
    c -= 7;
    let e = -c;
    out.push_str(&format!("{} {} {} {} {} {} {}\n", c.x, c.y, d.x, d.y, e.x, e.y, a * b));
    let mut f = Flags(0b1010) | Flags(1);
    f |= Flags(0x100);
    let g = !(f & Flags(0xff)) ^ Flags(5);
    let h = (f << 3) >> 1;
    let mut m = Mask(3) | Mask(64);
    m |= !Mask(0x7f) & Mask(0xf0);
    out.push_str(&format!("{} {} {} {} {}\n", f.0, g.0, h.0, m.0, (m ^ Mask(1)).0));
    let p = 7u32;
    let q = &p;
    out.push_str(&format!("{} {} {} {}\n", q + &p, q * 3, !q, q.pow(3)));
}

fn chars(out: &mut String) {
    let text = ['a', 'Z', '0', '9', ' ', '\t', '\n', '\r', '_', '~', '!', 'é', '€', '\u{1F600}', '\u{3000}', '\u{85}', '\u{7f}'];
    for i in 0..text.len() {
        let c = text[i];
        out.push_str(&format!("{} {} {} {}", c as u32, c.is_ascii(), c.is_ascii_digit(), c.is_ascii_alphabetic()));
        out.push_str(&format!(" {} {} {}", c.is_ascii_alphanumeric(), c.is_ascii_hexdigit(), c.is_ascii_lowercase()));
        out.push_str(&format!(" {} {} {}", c.is_ascii_uppercase(), c.is_ascii_punctuation(), c.is_ascii_graphic()));
        out.push_str(&format!(" {} {} {}", c.is_ascii_whitespace(), c.is_ascii_control(), c.is_whitespace()));
        out.push_str(&format!(" {} {} {}", c.is_control(), c.len_utf8(), c.len_utf16()));
        out.push_str(&format!(" {} {}", c.to_ascii_lowercase() as u32, c.to_ascii_uppercase() as u32));
        out.push_str(&format!(" {} {}", c.eq_ignore_ascii_case(&'A'), c.is_digit(16)));
        match c.to_digit(36) {
            Some(d) => out.push_str(&format!(" {}\n", d)),
            None => out.push_str(" -\n"),
        }
    }
    let codes: [u32; 6] = [0, 65, 0xd7ff, 0xd800, 0x10ffff, 0x110000];
    for i in 0..codes.len() {
        match char::from_u32(codes[i]) {
            Some(c) => out.push_str(&format!("{} ", c as u32)),
            None => out.push_str("- "),
        }
        match char::try_from(codes[i]) {
            Ok(c) => out.push_str(&format!("{};", c as u32)),
            Err(_) => out.push_str("err;"),
        }
    }
    let mut byte = b'q';
    byte.make_ascii_uppercase();
    out.push_str(&format!("{} {} {}\n", byte, b'7'.is_ascii_digit(), char::from(200u8) as u32));
    for n in 0..5u32 {
        match char::from_digit(n * 8, 36) {
            Some(c) => out.push_str(&format!("{} ", c as u32)),
            None => out.push_str("- "),
        }
    }
}

fn conversions(out: &mut String) {
    let wide: [i64; 9] = [0, 1, -1, 127, 128, 255, 256, i64::MIN, i64::MAX];
    for i in 0..wide.len() {
        let x = wide[i];
        match u8::try_from(x) {
            Ok(v) => out.push_str(&format!("{} ", v)),
            Err(_) => out.push_str("- "),
        }
        match i8::try_from(x) {
            Ok(v) => out.push_str(&format!("{} ", v)),
            Err(_) => out.push_str("- "),
        }
        let y: Result<u64, _> = x.try_into();
        match y {
            Ok(v) => out.push_str(&format!("{} ", v)),
            Err(_) => out.push_str("- "),
        }
        match i64::try_from(x as u64) {
            Ok(v) => out.push_str(&format!("{};", v)),
            Err(_) => out.push_str("-;"),
        }
    }
}

fn lazy(out: &mut String) {
    let mut calls = 0;
    for i in 0..4 {
        let v = (i % 2 == 0).then(|| {
            calls += 1;
            i * 10
        });
        debug_assert!(i > 100, "not in a release build");
        debug_assert_eq!(i, 100);
        match v {
            Some(v) => out.push_str(&format!("{} ", v)),
            None => out.push_str("- "),
        }
    }
    let less = match 3u32.cmp(&4) {
        std::cmp::Ordering::Less => 1,
        _ => 0,
    };
    out.push_str(&format!("{} {} {} {}\n", calls, less, 9u32.max(2).min(5), (-3i32).clamp(-1, 1)));
}

pub fn run() -> String {
    let mut out = String::new();
    operators(&mut out);
    chars(&mut out);
    conversions(&mut out);
    lazy(&mut out);
    out
}
