//! Narrowing and sign-changing casts inside match guards.
pub fn run() -> String {
    let mut out = String::new();
    for a in [0u16, 3, 40000, 65535] {
        for w in [1u64, 0x1_0000_0005] {
            let n = match a % 7 {
                m if (a as i16) < (m as i16) => 1,
                m if (w as u8) > 3 && (a as u8) > m as u8 => 2,
                m if -(w as i32) < -(m as i32) => 3,
                _ => 4,
            };
            out.push_str(&format!("{} {} {}\n", a, w, n));
        }
    }
    out
}
