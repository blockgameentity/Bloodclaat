// The operators and the gathering of a type that a macro declares in a `const _` block, as the inner
// type of `bitflags!`: nothing lists its impls, and their bodies are where the macro is.
trait Raw {
    type Internal;
}

macro_rules! operators {
    ($name:ident) => {
        impl ::core::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, other: $name) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl ::core::ops::BitOrAssign for $name {
            fn bitor_assign(&mut self, other: Self) {
                self.0 |= other.0;
            }
        }
        impl ::core::ops::Shl<u32> for $name {
            type Output = Self;
            fn shl(self, by: u32) -> Self {
                Self(self.0 << by)
            }
        }
        impl ::core::ops::Sub for $name {
            type Output = Self;
            fn sub(self, other: $name) -> Self {
                Self(self.0 & !other.0)
            }
        }
        impl ::core::ops::Not for $name {
            type Output = Self;
            fn not(self) -> Self {
                Self(!self.0 & 0xff)
            }
        }
        impl ::core::iter::Extend<$name> for $name {
            fn extend<T: ::core::iter::IntoIterator<Item = Self>>(&mut self, iterator: T) {
                for item in iterator {
                    *self |= item;
                }
            }
        }
        impl ::core::iter::FromIterator<$name> for $name {
            fn from_iter<T: ::core::iter::IntoIterator<Item = Self>>(iterator: T) -> Self {
                let mut result = Self(0);
                result.extend(iterator);
                result
            }
        }
        impl ::core::iter::IntoIterator for $name {
            type Item = u32;
            type IntoIter = Bits;
            fn into_iter(self) -> Self::IntoIter {
                Bits(self.0)
            }
        }
    };
}

pub struct Bits(u32);

impl Iterator for Bits {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        let low = self.0 & self.0.wrapping_neg();
        self.0 ^= low;
        Some(low)
    }
}

macro_rules! flags {
    ($name:ident) => {
        #[derive(Clone, Copy)]
        pub struct $name(<$name as Raw>::Internal);
        operators_of_outer!($name);

        const _: () = {
            #[derive(Clone, Copy)]
            pub struct Inner(u32);
            operators!(Inner);

            impl Raw for $name {
                type Internal = Inner;
            }

            impl $name {
                pub fn of(bits: u32) -> Self {
                    Self(Inner(bits))
                }
                pub fn bits(&self) -> u32 {
                    self.0 .0
                }
                pub fn mixed(self, other: Self) -> Self {
                    let mut all = (self.0 | other.0) - Inner(1);
                    all |= Inner(1) << 6;
                    Self(!all)
                }
                pub fn gathered(parts: Vec<u32>) -> Self {
                    let mut all: Inner = parts.into_iter().map(|n| Inner(n)).collect();
                    all.extend(vec![Inner(16), Inner(32)]);
                    Self(all)
                }
                pub fn walked(self) -> String {
                    let mut out = String::new();
                    for bit in self.0 {
                        out.push_str(&format!("{bit},"));
                    }
                    out
                }
            }
        };
    };
}

macro_rules! operators_of_outer {
    ($name:ident) => {
        impl ::core::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, other: $name) -> Self {
                Self::of(self.bits() | other.bits())
            }
        }
    };
}

flags!(Caps);

fn main() {
    let both = Caps::of(3) | Caps::of(8);
    println!("{} {}", both.bits(), both.walked());
    println!("{}", both.mixed(Caps::of(4)).bits());
    let all = Caps::gathered(vec![1, 4]);
    println!("{} {}", all.bits(), all.walked());
}
