//! Transcendental functions, to the last bit, over edge and ordinary values.
use std::hint::black_box;

macro_rules! sweep {
    ($name:ident, $t:ty) => {
        fn $name(out: &mut String) {
            let show = |x: $t| -> u64 { if x.is_nan() { 1 } else { x.to_bits() as u64 } };
            let vals: [$t; 22] = [0.0, -0.0, 1e-30, 0.1, -0.1, 0.5, -0.5, 0.999, 1.0, -1.0, 1.5, -2.5, 3.141592653589793, 10.0, 100.7, -100.7, 710.0, 1e10, 1e22, <$t>::INFINITY, <$t>::NEG_INFINITY, <$t>::NAN];
            for i in 0..vals.len() {
                let a = black_box(vals[i]);
                out.push_str(&format!("{} {} {} {}", show(a.sin()), show(a.cos()), show(a.tan()), show(a.asin())));
                out.push_str(&format!(" {} {} {} {}", show(a.acos()), show(a.atan()), show(a.sinh()), show(a.cosh())));
                out.push_str(&format!(" {} {} {} {}", show(a.tanh()), show(a.asinh()), show(a.acosh()), show(a.atanh())));
                out.push_str(&format!(" {} {} {} {}", show(a.exp()), show(a.exp2()), show(a.exp_m1()), show(a.ln())));
                out.push_str(&format!(" {} {} {} {}", show(a.ln_1p()), show(a.log2()), show(a.log10()), show(a.cbrt())));
                let (s, c) = a.sin_cos();
                out.push_str(&format!(" {} {}\n", show(s), show(c)));
                for j in 0..vals.len() {
                    let b = black_box(vals[j]);
                    out.push_str(&format!("{} {} {} {} ", show(a.powf(b)), show(a.atan2(b)), show(a.hypot(b)), show(a.log(b))));
                    out.push_str(&format!("{}\n", show((a + b).sin() * <$t>::cos(b))));
                }
            }
        }
    };
}

sweep!(single, f32);
sweep!(double, f64);

/// Many values of every size, where a `cbrt` that is one unit off would show.
fn roots(out: &mut String) {
    let mut bits = 0x3ff0_0000_0000_0001u64;
    let (mut wide, mut narrow) = (0u64, 0u64);
    for i in 0..300000u32 {
        bits = bits.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
        let x = f64::from_bits(if i % 2 == 0 { bits } else { bits >> 12 | 1023 << 52 });
        let y = f32::from_bits((bits >> 32) as u32);
        if !x.is_nan() {
            wide = wide.wrapping_mul(31).wrapping_add(x.cbrt().to_bits());
        }
        if !y.is_nan() {
            narrow = narrow.wrapping_mul(31).wrapping_add(y.cbrt().to_bits() as u64);
        }
    }
    out.push_str(&format!("{} {}\n", wide, narrow));
}

pub fn run() -> String {
    let mut out = String::new();
    single(&mut out);
    double(&mut out);
    roots(&mut out);
    out
}
