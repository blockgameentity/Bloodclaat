//! Blocks a macro writes whose methods say nothing of the type they are for, as `syn`'s tokens have,
//! and methods it writes for tuples and atomics.
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};

pub trait Token {
    fn peek(text: &str) -> bool;
    fn display() -> &'static str;
}

macro_rules! define_keywords {
    ($($token:literal pub struct $name:ident)*) => {
        $(
            pub struct $name {
                pub at: usize,
            }

            impl Default for $name {
                fn default() -> Self {
                    $name { at: $token.len() }
                }
            }

            impl Token for $name {
                fn peek(text: &str) -> bool {
                    text.starts_with($token)
                }

                fn display() -> &'static str {
                    concat!("`", $token, "`")
                }
            }
        )*
    };
}

define_keywords! {
    "abstract" pub struct Abstract
    "as" pub struct As
    "break" pub struct Break
}

pub struct Group;

impl Token for Group {
    fn peek(text: &str) -> bool {
        text.is_empty()
    }

    fn display() -> &'static str {
        "group"
    }
}

fn seen<T: Token>(text: &str) -> String {
    format!("{}:{}", T::display(), T::peek(text))
}

pub trait Total {
    fn total(&self) -> u64;
}

macro_rules! totals {
    ($($name:ident $at:tt),+) => {
        impl<$($name: Total),+> Total for ($($name,)+) {
            fn total(&self) -> u64 {
                0 $(+ self.$at.total())+
            }
        }
    };
}

impl Total for u32 {
    fn total(&self) -> u64 {
        *self as u64
    }
}

totals!(A 0, B 1);
totals!(A 0, B 1, C 2);

macro_rules! loaded {
    ($($ty:ident)*) => {
        $(
            impl Total for $ty {
                fn total(&self) -> u64 {
                    self.load(Ordering::Relaxed) as u64
                }
            }
        )*
    };
}

loaded!(AtomicBool AtomicU16 AtomicU64);

pub fn run() -> String {
    let all = [seen::<Abstract>("abstract"), seen::<As>("abstract"), seen::<Break>("break it"), seen::<Group>("")];
    let sizes = Abstract::default().at * 100 + As::default().at * 10 + Break::default().at;
    let two = (7u32, 20u32).total();
    let three = (300u32, 4000u32, 1u32).total();
    let loaded = [AtomicBool::new(true).total(), AtomicU16::new(20).total(), AtomicU64::new(1 << 40).total()];
    format!("{all:?} {sizes} {two} {three} {loaded:?}")
}
