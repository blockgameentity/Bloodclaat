//! `transmute` between numbers, and from integers to enums without fields.
use std::mem::transmute;

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum Op {
    Nop,
    Add,
    Halt = 40,
    Trap,
}

#[repr(i32)]
#[derive(Clone, Copy)]
pub enum Sign {
    Minus = -1,
    Zero,
    Plus,
}

// No `repr`: rustc still proves the one byte when it takes the transmute.
#[derive(Clone, Copy)]
pub enum Reg {
    Ax,
    Cx,
    Dx,
}

#[derive(Clone, Copy)]
pub enum Temp {
    Cold = -5,
    Mild,
    Hot = 5,
}

fn name(s: Sign) -> &'static str {
    match s {
        Sign::Minus => "minus",
        Sign::Zero => "zero",
        Sign::Plus => "plus",
    }
}

fn op(n: u8) -> Op {
    unsafe { transmute::<u8, Op>(n) }
}

fn sign(n: u32) -> Sign {
    unsafe { transmute(n) }
}

pub fn run() -> String {
    let mut out = String::new();
    for n in [0u8, 1, 40, 41] {
        out.push_str(&format!("{}\n", op(n) as u32));
    }
    out.push_str(&format!("{} {}\n", name(sign(u32::MAX)), name(sign(1))));
    let dx: Reg = unsafe { transmute(2u8) };
    let mild: Temp = unsafe { transmute(-4i8) };
    let cold: Temp = unsafe { transmute(251u8) };
    out.push_str(&format!("{} {} {}\n", dx as u32, mild as i32, cold as i32));
    let back: i32 = unsafe { transmute(Sign::Minus) };
    let wide: u64 = unsafe { transmute(-2i64) };
    let narrow: i8 = unsafe { transmute(200u8) };
    out.push_str(&format!("{} {} {}\n", back, wide, narrow));
    let bits: u32 = unsafe { transmute(1.5f32) };
    let signed: i64 = unsafe { transmute(-0.0f64) };
    let float: f32 = unsafe { transmute(0x4049_0fdbu32) };
    let flag: u8 = unsafe { transmute(true) };
    out.push_str(&format!("{} {} {} {}\n", bits, signed, float.to_bits(), flag));
    out
}
