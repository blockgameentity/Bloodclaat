//@ gap: width: no body in the dump
//@ gap: wrapped: no body in the dump
// Blocks a macro writes whose bodies are one text and not one code: each would take any of the three
// for its own by the text, and answer wrongly.
// The same text and another value: what is resolved differs, a constant of the type or its width.
pub trait Limits {
    const TOP: u64;
    fn width() -> usize;
    fn wrapped() -> u64;
}

macro_rules! limits {
    ($($type:ident)*) => {$(
        impl Limits for $type {
            const TOP: u64 = $type::MAX as u64;
            fn width() -> usize { size_of::<$type>() }
            fn wrapped() -> u64 { let all: $type = 200; all.wrapping_add(100) as u64 }
        }
    )*};
}

limits! { u8 u16 u32 }

pub fn run() -> String {
    format!("{} {} {}", <u8 as Limits>::width(), <u16 as Limits>::width(), <u32 as Limits>::wrapped())
}
