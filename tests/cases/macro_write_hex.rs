//! Methods a macro writes for several numbers, which take a writer by value: each body has to find its item.
use std::fmt::{self, Write};

pub trait WriteHex {
    fn write_hex<W: fmt::Write>(&self, writer: W) -> fmt::Result;
}

macro_rules! impl_bits {
    ($($u:ty, $i:ty,)*) => {
        $(
            impl WriteHex for $u {
                fn write_hex<W: fmt::Write>(&self, mut writer: W) -> fmt::Result {
                    write!(writer, "{:x}", self)
                }
            }

            impl WriteHex for $i {
                fn write_hex<W: fmt::Write>(&self, mut writer: W) -> fmt::Result {
                    write!(writer, "{:x}", self)
                }
            }
        )*
    }
}

impl_bits! {
    u8, i8,
    u32, i32,
    u128, i128,
}

pub fn to_writer<B: WriteHex>(b: &B, mut writer: impl Write) -> fmt::Result {
    writer.write_str("0x")?;
    b.write_hex(&mut writer)
}

pub fn run() -> String {
    let mut out = String::new();
    to_writer(&200u8, &mut out).unwrap();
    to_writer(&-2i8, &mut out).unwrap();
    to_writer(&70000u32, &mut out).unwrap();
    to_writer(&-5i128, &mut out).unwrap();
    out
}
