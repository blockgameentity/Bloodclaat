fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

pub fn run() -> String {
    let w = wide("a\u{e9}\u{1F600}z");
    let back = String::from_utf16_lossy(&w[..w.len() - 1]);
    let bad = String::from_utf16_lossy(&[0x41, 0xd800, 0x42, 0xdc00, 0xd83d]);
    let n = "h\u{10000}".encode_utf16().count();
    let low = "ab".encode_utf16().map(|u| u as u32).sum::<u32>();
    let name: Vec<u16> = "x.y\0".encode_utf16().collect();
    format!("{w:?} {back} {bad} {n} {low} {}", name.len())
}
