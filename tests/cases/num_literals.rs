//! Literals too large for their type, which Rust truncates where the lint is allowed.
#![allow(overflowing_literals)]

const WIDE: i32 = 0x1_0000_0000;
const HIGH: i32 = 0xffff_ffff;
const BYTE: i8 = 0x1ff;
const SIGN: i8 = 128;
const MIN: i8 = -128;
const SMALL: u8 = 0x1234;
const LONG: i64 = 0xffff_ffff_ffff_fff0;
const WORD: u32 = 0x2_0000_0003;

pub fn run() -> String {
    let local: i16 = 0x18000;
    let other: u16 = 70000;
    let negated: i32 = -0xffff_ffff;
    format!("{WIDE} {HIGH} {BYTE} {SIGN} {MIN} {SMALL} {LONG} {WORD} {local} {other} {negated}\n")
}
