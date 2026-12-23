//! `overflowing_add` and `overflowing_sub` on every signed width.
macro_rules! check {
    ($out:ident, $t:ty) => {
        for a in [<$t>::MIN, -1, 0, 1, <$t>::MAX] {
            for b in [<$t>::MIN, -1, 0, 1, <$t>::MAX] {
                let (x, y) = a.overflowing_add(b);
                let (z, w) = a.overflowing_sub(b);
                $out.push_str(&format!("{} {} {} {}\n", x, y, z, w));
            }
        }
    };
}

pub fn run() -> String {
    let mut out = String::new();
    check!(out, i8);
    check!(out, i16);
    check!(out, i32);
    check!(out, i64);
    check!(out, isize);
    out
}
