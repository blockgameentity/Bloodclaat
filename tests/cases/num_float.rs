//! Float methods and every numeric cast, over edge values.
macro_rules! floats {
    ($name:ident, $t:ty, $bits:ty) => {
        fn $name(out: &mut String) {
            let vals: [$t; 20] = [0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -2.5, 2.5, 100.7, -100.7, 1e10, -1e20, 3e38, <$t>::MIN_POSITIVE, <$t>::MAX, <$t>::MIN, <$t>::INFINITY, <$t>::NEG_INFINITY, <$t>::NAN];
            for i in 0..vals.len() {
                let a = vals[i];
                out.push_str(&format!("{} {} {} {} {}", show(a), show(a.abs()), show(a.floor()), show(a.ceil()), show(a.trunc())));
                out.push_str(&format!(" {} {} {}", show(a.round()), show(a.round_ties_even()), show(a.fract())));
                out.push_str(&format!(" {} {} {}", show(a.sqrt()), show(a.recip()), show(a.signum())));
                out.push_str(&format!(" {} {}", show(a.to_degrees()), show(a.to_radians())));
                out.push_str(&format!(" {} {} {}", a.is_nan(), a.is_finite(), a.is_infinite()));
                out.push_str(&format!(" {} {}", a.is_sign_negative(), a.is_sign_positive()));
                out.push_str(&format!(" {} {}", a.is_normal(), a.is_subnormal()));
                out.push_str(&format!(" {} {} {}", show(a.powi(3)), show(a.powi(-2)), show(a.powi(0))));
                let le = a.to_le_bytes();
                let be = a.to_be_bytes();
                out.push_str(&format!(" {} {} {} {}", le[0], be[0], show(<$t>::from_le_bytes(le)), show(<$t>::from_be_bytes(be))));
                out.push_str(&format!(" {} {}\n", show(<$t>::from_bits(a.to_bits())), show(-a)));
                out.push_str(&format!("to {} {} {} {}", a as u8, a as u16, a as u32, a as u64));
                out.push_str(&format!(" {} {} {} {}", a as i8, a as i16, a as i32, a as i64));
                out.push_str(&format!(" {} {} {} {}\n", a as usize, a as isize, show32(a as f32), show64(a as f64)));
                for j in 0..vals.len() {
                    let b = vals[j];
                    out.push_str(&format!("{} {} : {} {}", i, j, show(a.min(b)), show(a.max(b))));
                    out.push_str(&format!(" {} {} {}", show(a % b), show(a.rem_euclid(b)), show(a.copysign(b))));
                    out.push_str(&format!(" {} {} {}", show(a + b), show(a * b), show(a / b)));
                    out.push_str(&format!(" {} {} {} {}", show(a.mul_add(b, 1.5)), a < b, a == b, a >= b));
                    let order = match a.total_cmp(&b) {
                        std::cmp::Ordering::Less => 1,
                        std::cmp::Ordering::Equal => 2,
                        std::cmp::Ordering::Greater => 3,
                    };
                    out.push_str(&format!(" {}", order));
                    if b >= -1.0 {
                        out.push_str(&format!(" {}", show(a.clamp(-1.0, b))));
                    }
                    out.push_str("\n");
                }
            }
        }
    };
}

/// The bits, every NaN as one: Rust leaves their sign and payload open.
fn show32(x: f32) -> u32 {
    if x.is_nan() {
        1
    } else {
        x.to_bits()
    }
}

fn show64(x: f64) -> u64 {
    if x.is_nan() {
        1
    } else {
        x.to_bits()
    }
}

mod single {
    fn show(x: f32) -> u32 {
        super::show32(x)
    }
    use super::{show32, show64};
    floats!(sweep, f32, u32);
    pub fn go(out: &mut String) {
        sweep(out)
    }
}

mod double {
    fn show(x: f64) -> u64 {
        super::show64(x)
    }
    use super::{show32, show64};
    floats!(sweep, f64, u64);
    pub fn go(out: &mut String) {
        sweep(out)
    }
}

macro_rules! from_int {
    ($name:ident, $t:ty) => {
        fn $name(out: &mut String) {
            let vals: [$t; 7] = [0, 1, 3, <$t>::MAX / 3, <$t>::MAX - 1, <$t>::MAX, <$t>::MIN];
            for i in 0..vals.len() {
                let x = vals[i];
                out.push_str(&format!("{} {} {}", x, (x as f32).to_bits(), (x as f64).to_bits()));
                out.push_str(&format!(" {} {} {} {}", x as u8, x as u16, x as u32, x as u64));
                out.push_str(&format!(" {} {} {} {}", x as i8, x as i16, x as i32, x as i64));
                out.push_str(&format!(" {} {}\n", x as usize, x as isize));
            }
        }
    };
}

from_int!(from_u8, u8);
from_int!(from_u16, u16);
from_int!(from_u32, u32);
from_int!(from_u64, u64);
from_int!(from_usize, usize);
from_int!(from_i8, i8);
from_int!(from_i16, i16);
from_int!(from_i32, i32);
from_int!(from_i64, i64);
from_int!(from_isize, isize);

pub fn run() -> String {
    let mut out = String::new();
    single::go(&mut out);
    double::go(&mut out);
    from_u8(&mut out);
    from_u16(&mut out);
    from_u32(&mut out);
    from_u64(&mut out);
    from_usize(&mut out);
    from_i8(&mut out);
    from_i16(&mut out);
    from_i32(&mut out);
    from_i64(&mut out);
    from_isize(&mut out);
    out
}
