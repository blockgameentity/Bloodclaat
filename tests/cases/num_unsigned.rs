//! Every integer method Rust's unsigned types share, over pairs of edge values.
macro_rules! sweep {
    ($name:ident, $t:ty, $s:ty) => {
        fn $name(out: &mut String) {
            let vals: [$t; 11] = [0, 1, 2, 3, 7, 10, 16, <$t>::MAX / 2, <$t>::MAX / 2 + 1, <$t>::MAX - 1, <$t>::MAX];
            let signed: [$s; 7] = [0, 1, -1, 5, -5, <$s>::MIN, <$s>::MAX];
            let counts: [u32; 9] = [0, 1, 7, 8, 15, 31, 63, 64, 200];
            for i in 0..vals.len() {
                let a = vals[i];
                out.push_str(&format!("{} bits {} {} {} {} {}", a, a.count_ones(), a.count_zeros(), a.leading_zeros(), a.trailing_zeros(), a.leading_ones()));
                out.push_str(&format!(" {} {} {}", a.trailing_ones(), a.reverse_bits(), a.swap_bytes()));
                out.push_str(&format!(" {} {} {} {}", a.to_be(), <$t>::from_be(a), a.to_le(), <$t>::from_le(a)));
                out.push_str(&format!(" {} {} {}", a.is_power_of_two(), a.wrapping_neg(), a.isqrt()));
                let p = if a < <$t>::MAX / 2 { a.next_power_of_two() } else { 0 };
                out.push_str(&format!(" next {} {}", p, opt(a.checked_next_power_of_two())));
                out.push_str(&format!(" log {} {}", opt32(a.checked_ilog2()), opt32(a.checked_ilog10())));
                if a != 0 {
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
                        out.push_str(&format!(" {} {} {} {}", a / b, a % b, a.wrapping_div(b), a.wrapping_rem(b)));
                        out.push_str(&format!(" {} {} {}", a.div_euclid(b), a.rem_euclid(b), a.div_ceil(b)));
                        out.push_str(&format!(" {}", opt(a.checked_next_multiple_of(b))));
                    }
                    out.push_str(&format!(" {} {} {} {}", a.abs_diff(b), a.is_multiple_of(b), a.midpoint(b), a & b | a ^ b));
                    out.push_str(&format!(" {} {} {}\n", a.max(b), a.min(b), a < b));
                }
                for j in 0..signed.len() {
                    let b = signed[j];
                    let (x, p) = a.overflowing_add_signed(b);
                    out.push_str(&format!("{} {} signed {} {} {} {}", a, b, x, p, a.wrapping_add_signed(b), opt(a.checked_add_signed(b))));
                    out.push_str(&format!(" {}\n", a.saturating_add_signed(b)));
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

fn opt32(x: Option<u32>) -> String {
    match x {
        Some(v) => format!("{}", v),
        None => String::from("-"),
    }
}

mod a {
    use super::opt32;
    sweep!(sweep_u8, u8, i8);
    pub fn go(out: &mut String) {
        sweep_u8(out)
    }
}
mod b {
    use super::opt32;
    sweep!(sweep_u16, u16, i16);
    pub fn go(out: &mut String) {
        sweep_u16(out)
    }
}
mod c {
    use super::opt32;
    sweep!(sweep_u32, u32, i32);
    pub fn go(out: &mut String) {
        sweep_u32(out)
    }
}
mod d {
    use super::opt32;
    sweep!(sweep_u64, u64, i64);
    pub fn go(out: &mut String) {
        sweep_u64(out)
    }
}
mod e {
    use super::opt32;
    sweep!(sweep_usize, usize, isize);
    pub fn go(out: &mut String) {
        sweep_usize(out)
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
