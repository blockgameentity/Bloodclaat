//! Byte strings: long ones, every kind of byte, and each place one may stand.

const MIXED: &[u8] = b"\x89PNG\r\n\t\"\\\0 {brace} $dollar ${both} \x7f\xff'end";
const FIXED: [u8; 4] = *b"\x00a\"$";

fn total(bytes: &[u8]) -> u32 {
    bytes.iter().map(|b| *b as u32).sum()
}

fn first_two(bytes: &[u8; 2]) -> u16 {
    u16::from_be_bytes(*bytes)
}

fn kind(bytes: &[u8]) -> &'static str {
    match bytes {
        b"GET" => "get",
        b"$\"\\" => "signs",
        b"" => "none",
        _ => "other",
    }
}

fn pick(short: bool) -> &'static [u8] {
    if short { b"ab" } else { b"a longer \x01 one" }
}

pub fn run() -> String {
    let chosen: &[u8] = if MIXED.len() > 3 { b"four" } else { b"no" };
    let matched: &[u8] = match chosen.len() {
        4 => b"\x04",
        _ => b"other",
    };
    let local = b"\x01\x02\x03";
    let mut owned = b"start ".to_vec();
    owned.extend_from_slice(b"and \xe2\x82\xac");
    owned.extend(b"!");
    let mut fixed = *b"abcd";
    fixed[1] = b'$';
    let spread: Vec<u8> = b"xyz".iter().rev().copied().collect();
    let mut out = format!("{} {} {:?}", MIXED.len(), total(MIXED), FIXED);
    out += &format!(" {} {} {}", total(local), local.len(), first_two(b"\x12\x34"));
    out += &format!(" {} {} {} {}", kind(b"GET"), kind(b"$\"\\"), kind(b""), kind(MIXED));
    out += &format!(" {:?} {:?} {:?}", pick(true), pick(false), String::from_utf8_lossy(&owned));
    out += &format!(" {:?} {:?} {}", fixed, spread, owned.starts_with(b"start"));
    out += &format!(" {} {:?}", b"abc".len(), b"abc" == local);
    for b in b"\x05\x06" {
        out += &format!(" {b}");
    }
    out + &format!(" {} {:?} {:?}", b"zz"[1], chosen, matched)
}
