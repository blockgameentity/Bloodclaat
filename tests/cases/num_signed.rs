//! Every integer method Rust's signed types share, over pairs of edge values.
macro_rules! sweep {
    ($name:ident, $t:ty, $u:ty) => {
        fn $name(out: &mut String) {
            let vals: [$t; 13] = [0, 1, -1, 2, -2, 7, -7, 10, <$t>::MIN, <$t>::MIN + 1, <$t>::MAX - 1, <$t>::MAX, -16];
            let unsigned: [$u; 6] = [0, 1, 5, <$u>::MAX / 2, <$u>::MAX / 2 + 1, <$u>::MAX];
            let counts: [u32; 9] = [0, 1, 7, 8, 15, 31, 63, 64, 201];
            for i in 0..vals.len() {
                let a = vals[i];
                out.push_str(&format!("{} bits {} {} {} {} {}", a, a.count_ones(), a.count_zeros(), a.leading_zeros(), a.trailing_zeros(), a.leading_ones()));
                out.push_str(&format!(" {} {} {}", a.trailing_ones(), a.reverse_bits(), a.swap_bytes()));
                out.push_str(&format!(" {} {} {} {}", a.to_be(), <$t>::from_be(a), a.to_le(), <$t>::BITS));
                out.push_str(&format!(" {} {} {}", a.wrapping_neg(), a.wrapping_abs(), a.abs()));
                out.push_str(&format!(" {} {} {}", a.signum(), a.is_positive(), a.is_negative()));
                out.push_str(&format!(" {} {} {}", a.unsigned_abs(), a.saturating_neg(), a.saturating_abs()));
                out.push_str(&format!(" {} {}", opt(a.checked_neg()), opt(a.checked_abs())));
                let (x, p) = a.overflowing_neg();
                let (y, q) = a.overflowing_abs();
                out.push_str(&format!(" {} {} {} {}", x, p, y, q));
                out.push_str(&format!(" root {}", opt(a.checked_isqrt())));
                if a >= 0 {
                    out.push_str(&format!(" {}", a.isqrt()));
                }
                if a > 0 {
                    out.push_str(&format!(" {} {}", a.ilog2(), a.ilog10()));
                }
                let le = a.to_le_bytes();
                let be = a.to_be_bytes();
                for k in 0..le.len() {
                    out.push_str(&format!(" {}:{}", le[k], be[k]));
                }
                out.push_str(&format!(" back {} {}\n", <$t>::from_le_bytes(le), <$t>::from_be_bytes(be)));
                for j in 0..vals.len() {
                    let b = vals[j];
                    let (x, p) = a.overflowing_add(b);
                    let (y, q) = a.overflowing_sub(b);
                    let (z, r) = a.overflowing_mul(b);
                    out.push_str(&format!("{} {} : {} {} {} {} {} {}", a, b, x, p, y, q, z, r));
                    out.push_str(&format!(" w {} {} {}", a.wrapping_add(b), a.wrapping_sub(b), a.wrapping_mul(b)));
                    out.push_str(&format!(" s {} {} {}", a.saturating_add(b), a.saturating_sub(b), a.saturating_mul(b)));
                    out.push_str(&format!(" c {} {} {}", opt(a.checked_add(b)), opt(a.checked_sub(b)), opt(a.checked_mul(b))));
                    out.push_str(&format!(" d {} {}", opt(a.checked_div(b)), opt(a.checked_rem(b))));
                    if b != 0 {
                        out.push_str(&format!(" {} {} {}", a.wrapping_div(b), a.wrapping_rem(b), a.saturating_div(b)));
                        let (x, p) = a.overflowing_div(b);
                        let (y, q) = a.overflowing_rem(b);
                        out.push_str(&format!(" {} {} {} {}", x, p, y, q));
                        if !(a == <$t>::MIN && b == -1) {
                            out.push_str(&format!(" {} {} {} {}", a / b, a % b, a.div_euclid(b), a.rem_euclid(b)));
                        }
                    }
                    out.push_str(&format!(" {} {} {}", a.abs_diff(b), a.midpoint(b), a & b | a ^ b));
                    out.push_str(&format!(" {} {} {}\n", a.max(b), a.min(b), a.clamp(-7, 10)));
                }
                for j in 0..unsigned.len() {
                    let b = unsigned[j];
                    let (x, p) = a.overflowing_add_unsigned(b);
                    let (y, q) = a.overflowing_sub_unsigned(b);
                    out.push_str(&format!("{} {} unsigned {} {} {} {}", a, b, x, p, y, q));
                    out.push_str(&format!(" {} {}", a.wrapping_add_unsigned(b), a.wrapping_sub_unsigned(b)));
                    out.push_str(&format!(" {} {}", opt(a.checked_add_unsigned(b)), opt(a.checked_sub_unsigned(b))));
                    out.push_str(&format!(" {} {}\n", a.saturating_add_unsigned(b), a.saturating_sub_unsigned(b)));
                }
                for j in 0..counts.len() {
                    let n = counts[j];
                    let (x, p) = a.overflowing_shl(n);
                    let (y, q) = a.overflowing_shr(n);
                    let (z, r) = a.overflowing_pow(n);
                    out.push_str(&format!("{} {} by {} {} {} {} {} {}", a, n, x, p, y, q, z, r));
                    out.push_str(&format!(" {} {} {} {}", a.wrapping_shl(n), a.wrapping_shr(n), opt(a.checked_shl(n)), opt(a.checked_shr(n))));
                    out.push_str(&format!(" {} {} {}", a.wrapping_pow(n), a.pow(n), a.saturating_pow(n)));
                    out.push_str(&format!(" {} {} {}", opt(a.checked_pow(n)), a.rotate_left(n), a.rotate_right(n)));
                    out.push_str(&format!(" {} {}\n", a << (n % <$t>::BITS), a >> 1));
                }
            }
        }

        fn opt(x: Option<$t>) -> String {
            match x {
                Some(v) => format!("{}", v),
                None => String::from("-"),
            }
        }
    };
}

mod a {
    sweep!(sweep_i8, i8, u8);
    pub fn go(out: &mut String) {
        sweep_i8(out)
    }
}
mod b {
    sweep!(sweep_i16, i16, u16);
    pub fn go(out: &mut String) {
        sweep_i16(out)
    }
}
mod c {
    sweep!(sweep_i32, i32, u32);
    pub fn go(out: &mut String) {
        sweep_i32(out)
    }
}
mod d {
    sweep!(sweep_i64, i64, u64);
    pub fn go(out: &mut String) {
        sweep_i64(out)
    }
}
mod e {
    sweep!(sweep_isize, isize, usize);
    pub fn go(out: &mut String) {
        sweep_isize(out)
    }
}

pub fn run() -> String {
    let mut out = String::new();
    a::go(&mut out);
    b::go(&mut out);
    c::go(&mut out);
    d::go(&mut out);
    e::go(&mut out);
    out
}
