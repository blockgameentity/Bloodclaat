//! The Euclidean division family, called as methods and through the type.
macro_rules! sweep {
    ($name:ident, $t:ty, $vals:expr) => {
        fn $name() {
            let vals: [$t; 8] = $vals;
            for a in vals {
                for b in vals {
                    print!("{} {}: {:?} {:?}", a, b, a.checked_div_euclid(b), <$t>::checked_rem_euclid(a, b));
                    if b != 0 {
                        print!(" {} {}", a.wrapping_div_euclid(b), <$t>::wrapping_rem_euclid(a, b));
                        let (q, p) = a.overflowing_div_euclid(b);
                        let (r, s) = <$t>::overflowing_rem_euclid(a, b);
                        print!(" {} {} {} {}", q, p, r, s);
                    }
                    println!();
                }
            }
        }
    };
}

sweep!(signed, i8, [0, 1, -1, 7, -7, 3, i8::MIN, i8::MAX]);
sweep!(wide, i64, [0, 1, -1, 7, -7, 3, i64::MIN, i64::MAX]);
sweep!(unsigned, u32, [0, 1, 2, 7, 9, 3, 100, u32::MAX]);

fn main() {
    signed();
    wide();
    unsigned();
}
