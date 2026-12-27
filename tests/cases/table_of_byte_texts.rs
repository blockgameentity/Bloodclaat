// A static table of byte texts of different lengths inside a function: chrono's `LONG_MONTH_SUFFIXES`.
fn long_month(s: &str, month: u8) -> &str {
    static SUFFIXES: [&[u8]; 5] = [b"uary", b"ruary", b"ch", b"il", b""];
    let mut s = s;
    let suffix = SUFFIXES[month as usize];
    if s.len() >= suffix.len() && s.as_bytes()[..suffix.len()].eq_ignore_ascii_case(suffix) {
        s = &s[suffix.len()..];
    }
    s
}

fn main() {
    println!("{:?} {:?}", long_month("UARY 1", 0), long_month("ruar", 1));
    println!("{:?} {:?}", long_month("ch", 2), long_month(" x", 4));
}
