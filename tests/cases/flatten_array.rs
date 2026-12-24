//! A loop over an array of options that skips the empty ones.
fn joined(symbol: &str, dll: &str, export_as: Option<&str>) -> Vec<u8> {
    let mut strings = Vec::new();
    for s in [Some(symbol), Some(dll), export_as].into_iter().flatten() {
        strings.extend_from_slice(s.as_bytes());
        strings.push(0);
    }
    strings
}

pub fn run() -> String {
    let mut out = format!("{:?}\n{:?}", joined("a", "bc", None), joined("a", "b", Some("c")));
    let mut sum = 0;
    for n in [None, Some(3u32), None, Some(5)].into_iter().flatten() {
        sum = sum * 10 + n;
    }
    let all: Vec<u32> = [Some(1u32), None, Some(2)].into_iter().flatten().collect();
    out.push_str(&format!("\n{sum} {:?}", all));
    out
}
