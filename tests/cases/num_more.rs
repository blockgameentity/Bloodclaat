//! What the integer and float types have beside arithmetic: 128-bit methods at the edges, the
//! extremes spelled as calls, the constants that describe a float, and parsing 128-bit numbers.
use std::num::FpCategory;

fn some<T: std::fmt::Display>(x: Option<T>) -> String {
    match x {
        Some(v) => format!("{}", v),
        None => String::from("-"),
    }
}

fn unsigned(out: &mut String) {
    let vals: [u128; 6] = [0, 1, 7, 1 << 64, u128::MAX / 2 + 1, u128::MAX];
    for &a in &vals {
        out.push_str(&format!("{} {} {}", a.leading_ones(), a.trailing_ones(), u128::from_be(a)));
        out.push_str(&format!(" {} {} {}", a.to_be(), u128::from_le(a), a.to_le()));
        out.push_str(&format!(" {} {}", a.next_power_of_two(), some(a.checked_next_power_of_two())));
        out.push_str(&format!(" {} {:?}", some(a.checked_neg()), a.overflowing_neg()));
        for &n in &[0u32, 1, 127, 128, 130] {
            out.push_str(&format!(" {} {} {:?} {:?}", a.wrapping_shl(n), a.wrapping_shr(n), a.overflowing_shl(n), a.overflowing_shr(n)));
            out.push_str(&format!(" {} {}", some(a.checked_shl(n)), some(a.checked_shr(n))));
        }
        for &b in &vals {
            out.push_str(&format!(" {} {}", a.saturating_pow((b % 200) as u32), a.abs_diff(b)));
            out.push_str(&format!(" {} {}", some(a.checked_div_euclid(b)), some(a.checked_rem_euclid(b))));
            if b != 0 {
                out.push_str(&format!(" {} {} {} {}", a.div_euclid(b), a.rem_euclid(b), a.wrapping_div(b), a.wrapping_rem(b)));
                out.push_str(&format!(" {:?} {:?} {:?}", a.overflowing_div(b), a.overflowing_rem(b), a.overflowing_div_euclid(b)));
            }
        }
        out.push('\n');
    }
}

fn signed(out: &mut String) {
    let vals: [i128; 8] = [0, 1, -1, 7, -7, 1 << 64, i128::MIN, i128::MAX];
    for &a in &vals {
        out.push_str(&format!("{} {} {}", a.swap_bytes(), a.reverse_bits(), a.to_be()));
        out.push_str(&format!(" {} {}", a.leading_ones(), a.trailing_ones()));
        out.push_str(&format!(" {} {} {:?}", a.wrapping_abs(), some(a.checked_abs()), a.overflowing_abs()));
        out.push_str(&format!(" {} {:?}", some(a.checked_neg()), a.overflowing_neg()));
        for &n in &[0u32, 1, 127, 128, 130] {
            out.push_str(&format!(" {} {} {} {}", a.rotate_left(n), a.rotate_right(n), a.wrapping_shl(n), a.wrapping_shr(n)));
            out.push_str(&format!(" {} {}", some(a.checked_shl(n)), some(a.checked_shr(n))));
        }
        for &b in &vals {
            out.push_str(&format!(" {} {}", a.saturating_pow((b.unsigned_abs() % 200) as u32), a.abs_diff(b)));
            out.push_str(&format!(" {} {}", some(a.checked_div_euclid(b)), some(a.checked_rem_euclid(b))));
            if b != 0 {
                out.push_str(&format!(" {} {} {} {}", a.wrapping_div(b), a.wrapping_rem(b), a.wrapping_div_euclid(b), a.wrapping_rem_euclid(b)));
                out.push_str(&format!(" {:?} {:?}", a.overflowing_div(b), a.overflowing_rem(b)));
                out.push_str(&format!(" {:?} {:?}", a.overflowing_div_euclid(b), a.overflowing_rem_euclid(b)));
                if a != i128::MIN || b != -1 {
                    out.push_str(&format!(" {} {}", a.div_euclid(b), a.rem_euclid(b)));
                }
            }
        }
        out.push('\n');
    }
}

fn extremes(out: &mut String) {
    out.push_str(&format!("{} {} {} {}\n", u8::max_value(), i16::min_value(), u64::max_value(), i64::min_value()));
    out.push_str(&format!("{} {} {}\n", u128::max_value(), i128::min_value(), usize::max_value()));
    let pairs: [(u32, u32); 3] = [(7, 2), (0, 5), (u32::MAX, 1)];
    for &(a, b) in &pairs {
        out.push_str(&format!("{:?} {:?} ", a.overflowing_div(b), a.overflowing_rem(b)));
    }
    out.push('\n');
}

fn floats(out: &mut String) {
    out.push_str(&format!("{} {} {} {}\n", f32::RADIX, f32::MANTISSA_DIGITS, f32::DIGITS, f32::MIN_EXP));
    out.push_str(&format!("{} {} {}\n", f32::MAX_EXP, f32::MIN_10_EXP, f32::MAX_10_EXP));
    out.push_str(&format!("{} {} {} {}\n", f64::MANTISSA_DIGITS, f64::DIGITS, f64::MIN_EXP, f64::MAX_EXP));
    out.push_str(&format!("{} {}\n", f64::MIN_10_EXP, f64::MAX_10_EXP));
    out.push_str(&format!("{} {} {}\n", std::f64::consts::FRAC_2_PI, std::f64::consts::FRAC_2_SQRT_PI, std::f64::consts::FRAC_PI_8));
    out.push_str(&format!("{} {}\n", std::f32::consts::FRAC_2_PI, std::f32::consts::FRAC_2_SQRT_PI));
    for &x in &[0.0f64, -0.0, 1.5, f64::MIN_POSITIVE, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NAN] {
        let kind = match x.classify() {
            FpCategory::Nan => "nan",
            FpCategory::Infinite => "inf",
            FpCategory::Zero => "zero",
            FpCategory::Subnormal => "sub",
            FpCategory::Normal => "normal",
        };
        out.push_str(kind);
        out.push(' ');
    }
    out.push('\n');
}

fn parsed(out: &mut String) {
    let texts = ["0", "-0", "+17", "", "-", "1x", " 1", "340282366920938463463374607431768211455", "340282366920938463463374607431768211456",
        "170141183460469231731687303715884105727", "170141183460469231731687303715884105728", "-170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105729"];
    for t in texts {
        match t.parse::<u128>() {
            Ok(n) => out.push_str(&format!("{} ", n)),
            Err(e) => out.push_str(&format!("{} ", e)),
        }
        match t.parse::<i128>() {
            Ok(n) => out.push_str(&format!("{}\n", n)),
            Err(e) => out.push_str(&format!("{}\n", e)),
        }
    }
    out.push_str(&format!("{:?} {:?}\n", u128::from_str_radix("ffffffffffffffffffffffff", 16), i128::from_str_radix("-101", 2)));
}

pub fn run() -> String {
    let mut out = String::new();
    unsigned(&mut out);
    signed(&mut out);
    extremes(&mut out);
    floats(&mut out);
    parsed(&mut out);
    out
}
