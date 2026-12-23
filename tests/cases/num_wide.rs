//! u128 and i128: arithmetic, shifts, comparisons, casts and formatting over pairs of edge values.
const BIG: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;

fn opt(x: Option<u128>) -> String {
    match x {
        Some(v) => format!("{}", v),
        None => String::from("-"),
    }
}

fn opts(x: Option<i128>) -> String {
    match x {
        Some(v) => format!("{}", v),
        None => String::from("-"),
    }
}

fn unsigned(out: &mut String) {
    let vals: [u128; 12] = [0, 1, 2, 7, 10_000_000_000_000_000_000, u64::MAX as u128, 1 << 64, (1 << 64) + 1, BIG, u128::MAX / 2, u128::MAX - 1, u128::MAX];
    let counts: [u32; 9] = [0, 1, 7, 63, 64, 65, 127, 128, 200];
    for i in 0..vals.len() {
        let a = vals[i];
        out.push_str(&format!("{} {} {} {} {}", a, a.count_ones(), a.count_zeros(), a.leading_zeros(), a.trailing_zeros()));
        out.push_str(&format!(" {} {} {}", a.swap_bytes(), a.reverse_bits(), !a));
        out.push_str(&format!(" {} {} {} {}", a.is_power_of_two(), a as u64, a as u32, a as i8));
        out.push_str(&format!(" {} {} {}", a as i128, a as f64 as u128, a as f32 as u128));
        out.push_str(&format!(" {} {}", (a as f64).to_bits(), (a as f32).to_bits()));
        let le = a.to_le_bytes();
        let be = a.to_be_bytes();
        out.push_str(&format!(" {} {} {} {}\n", le[0], be[0], u128::from_le_bytes(le), u128::from_be_bytes(be)));
        for j in 0..vals.len() {
            let b = vals[j];
            let (x, p) = a.overflowing_add(b);
            let (y, q) = a.overflowing_sub(b);
            let (z, r) = a.overflowing_mul(b);
            out.push_str(&format!("{} {} : {} {} {} {} {} {}", a, b, x, p, y, q, z, r));
            out.push_str(&format!(" {} {} {}", a.wrapping_add(b), a.wrapping_sub(b), a.wrapping_mul(b)));
            out.push_str(&format!(" {} {} {}", a.saturating_add(b), a.saturating_sub(b), a.saturating_mul(b)));
            out.push_str(&format!(" {} {} {}", opt(a.checked_add(b)), opt(a.checked_sub(b)), opt(a.checked_mul(b))));
            out.push_str(&format!(" {} {}", opt(a.checked_div(b)), opt(a.checked_rem(b))));
            if b != 0 {
                out.push_str(&format!(" {} {}", a / b, a % b));
            }
            out.push_str(&format!(" {} {} {}", a & b, a | b, a ^ b));
            out.push_str(&format!(" {} {} {} {}\n", a == b, a < b, a.max(b), a.min(b)));
        }
        for j in 0..counts.len() {
            let n = counts[j];
            out.push_str(&format!("{} by {} {} {} {} {}", a, n, a << (n % 128), a >> (n % 128), a.rotate_left(n), a.rotate_right(n)));
            out.push_str(&format!(" {} {}\n", a.wrapping_pow(n), opt(a.checked_pow(n))));
        }
    }
}

fn signed(out: &mut String) {
    let vals: [i128; 13] = [0, 1, -1, 7, -7, 1 << 64, -(1 << 64), 170_000_000_000_000_000_000_000, -170_000_000_000_000_000_000_000, i128::MIN, i128::MIN + 1, i128::MAX - 1, i128::MAX];
    let counts: [u32; 7] = [0, 1, 63, 64, 65, 127, 200];
    for i in 0..vals.len() {
        let a = vals[i];
        out.push_str(&format!("{} {} {} {} {}", a, a.count_ones(), a.leading_zeros(), a.trailing_zeros(), !a));
        out.push_str(&format!(" {} {} {} {}", a.unsigned_abs(), a.signum(), a.is_negative(), a.is_positive()));
        out.push_str(&format!(" {} {} {} {}", a as u128, a as i64, a as u8, a.wrapping_neg()));
        out.push_str(&format!(" {} {}", a as f64 as i128, a as f32 as i128));
        out.push_str(&format!(" {} {}", (a as f64).to_bits(), (a as f32).to_bits()));
        out.push_str(&format!(" {}\n", i128::from_le_bytes(a.to_le_bytes())));
        for j in 0..vals.len() {
            let b = vals[j];
            let (x, p) = a.overflowing_add(b);
            let (y, q) = a.overflowing_sub(b);
            let (z, r) = a.overflowing_mul(b);
            out.push_str(&format!("{} {} : {} {} {} {} {} {}", a, b, x, p, y, q, z, r));
            out.push_str(&format!(" {} {} {}", a.saturating_add(b), a.saturating_sub(b), a.saturating_mul(b)));
            out.push_str(&format!(" {} {} {}", opts(a.checked_add(b)), opts(a.checked_sub(b)), opts(a.checked_mul(b))));
            out.push_str(&format!(" {} {}", opts(a.checked_div(b)), opts(a.checked_rem(b))));
            if b != 0 && !(a == i128::MIN && b == -1) {
                out.push_str(&format!(" {} {}", a / b, a % b));
            }
            out.push_str(&format!(" {} {} {} {}\n", a & b | a ^ b, a < b, a.max(b), a.min(b)));
        }
        for j in 0..counts.len() {
            let n = counts[j];
            out.push_str(&format!("{} by {} {} {} {} {}\n", a, n, a << (n % 128), a >> (n % 128), a.wrapping_pow(n), opts(a.checked_pow(n))));
        }
    }
}

fn casts(out: &mut String) {
    let floats: [f64; 14] = [0.0, -0.0, 0.5, -0.5, 1.5, -1.5, 1e19, 1e30, -1e30, 1e39, -1e39, f64::INFINITY, f64::NEG_INFINITY, f64::NAN];
    for i in 0..floats.len() {
        let x = floats[i];
        out.push_str(&format!("{} {} {} {}\n", x as u128, x as i128, x as f32 as u128, x as f32 as i128));
    }
    let small: [i64; 5] = [0, 1, -1, i64::MIN, i64::MAX];
    for i in 0..small.len() {
        let x = small[i];
        out.push_str(&format!("{} {} {} {}\n", x as u128, x as i128, x as u64 as u128, i128::from(x)));
    }
    let mut acc: u128 = BIG;
    let mut sum: i128 = 0;
    for i in 0..10u32 {
        acc = acc.wrapping_mul(BIG) + u128::from(i);
        acc ^= acc >> 61;
        sum += (acc >> 100) as i128;
        sum = -sum;
        sum <<= 3;
    }
    out.push_str(&format!("{} {}\n", acc, sum));
    out.push_str(&format!("{:x} {:X} {:o} {:b}\n", BIG, -5i128, u128::MAX, 5u128));
    out.push_str(&format!("{:#040x} {:+} {:>45} {:<45}| {:?}\n", BIG, 12i128, i128::MIN, 7u128, -BIG.cast_signed()));
    out.push_str(&format!("{} {}\n", u128::BITS, BIG.to_string()));
}

pub fn run() -> String {
    let mut out = String::new();
    unsigned(&mut out);
    signed(&mut out);
    casts(&mut out);
    out
}
