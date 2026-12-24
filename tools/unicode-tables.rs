//! Writes `runtime/unicode.blood` and, for `case`, `runtime/unicode_case.blood` from the Unicode data of the Rust toolchain translated code came from.
//!
//!     rustc tools/unicode-tables.rs -o /tmp/unicode-tables && /tmp/unicode-tables > runtime/unicode.blood
//!     /tmp/unicode-tables case > runtime/unicode_case.blood

/// Inclusive ranges of the code points `test` holds for.
fn ranges(test: impl Fn(char) -> bool) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for n in 128..=0x10ffff {
        if !char::from_u32(n).is_some_and(&test) {
            continue;
        }
        match out.last_mut() {
            Some(end) if *end + 1 == n => *end = n,
            _ => out.extend([n, n]),
        }
    }
    out
}

/// Runs `from, to, step, image of from` whose images advance with them.
fn mapping(map: impl Fn(char) -> Vec<char>) -> (Vec<u32>, Vec<u32>) {
    let mut single: Vec<[u32; 4]> = Vec::new();
    let mut longer = Vec::new();
    for c in (128..=0x10ffff).filter_map(char::from_u32) {
        let to = map(c);
        let n = c as u32;
        if to == [c] {
            continue;
        }
        if to.len() > 1 {
            longer.extend([n, to[0] as u32, to[1] as u32, to.get(2).map_or(0, |&x| x as u32)]);
            continue;
        }
        let m = to[0] as u32;
        if let Some(run) = single.last_mut() {
            let [from, last, step, image] = *run;
            let next = if step == 0 { n - last } else { step };
            if next <= 2 && n == last + next && m.wrapping_sub(n) == image.wrapping_sub(from) {
                *run = [from, n, next, image];
                continue;
            }
        }
        single.push([n, n, 0, m]);
    }
    (single.concat(), longer)
}

fn table(name: &str, values: &[u32]) {
    println!("\nconst {name}: [u32; {}] = [", values.len());
    for line in values.chunks(12) {
        println!("    {},", line.iter().map(u32::to_string).collect::<Vec<_>>().join(", "));
    }
    println!("]");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("case") {
        return case_tables();
    }
    let (major, minor, patch) = char::UNICODE_VERSION;
    println!("/// Unicode {major}.{minor}.{patch} tables for `char` and `str`, made by `tools/unicode-tables.rs`.");
    println!("namespace bloodclaat.rt");
    table("DEBUG_ESCAPES", &ranges(|c| c.escape_debug().count() > 1 && format!("{c:?}").len() > c.len_utf8() + 2));
    table("ALPHABETIC", &ranges(char::is_alphabetic));
    table("NUMERIC", &ranges(char::is_numeric));
    table("LOWERCASE", &ranges(char::is_lowercase));
}

fn case_tables() {
    println!("/// Unicode's tables of upper and lower case, made by `tools/unicode-tables.rs case`, and what reads all the tables.");
    println!("namespace bloodclaat.rt");
    table("UPPERCASE", &ranges(char::is_uppercase));
    // What the final-sigma rule asks about, read back from `to_lowercase` itself.
    let cased = |c: char| format!("{c}\u{3a3}").to_lowercase().ends_with('\u{3c2}');
    table("CASED", &ranges(cased));
    table("CASE_IGNORABLE", &ranges(|c| !cased(c) && format!("A{c}\u{3a3}").to_lowercase().ends_with('\u{3c2}')));
    for (name, (single, longer)) in [
        ("LOWER", mapping(|c| c.to_lowercase().collect())),
        ("UPPER", mapping(|c| c.to_uppercase().collect())),
    ] {
        table(&format!("{name}_RUNS"), &single);
        table(&format!("{name}_LONG"), &longer);
    }
    print!("{}", FUNCTIONS);
}

const FUNCTIONS: &str = r#"
/// Whether `c` falls in one of the sorted `lo, hi` pairs.
fn within(table: [u32], c: u32) -> bool {
    let lo: u64 = 0
    let hi = table.len() / 2
    while lo < hi {
        let mid = (lo + hi) / 2
        if c < table[mid * 2] { hi = mid } else if c > table[mid * 2 + 1] { lo = mid + 1 } else { return true }
    }
    false
}

/// Whether `{:?}` writes the non-ASCII `c` as `\u{..}`.
pub fn debug_escapes(c: u32) -> bool { bloodclaat.rt.within(DEBUG_ESCAPES, c) }

pub fn is_whitespace(c: u32) -> bool {
    c >= 9 && c <= 13 || c == 32 || c == 133 || c == 160 || c == 5760 || c >= 8192 && c <= 8202 || c == 8232 || c == 8233 || c == 8239 || c == 8287 || c == 12288
}

pub fn is_ascii_whitespace(c: u32) -> bool { c == 9 || c == 10 || c == 12 || c == 13 || c == 32 }
pub fn is_ascii_digit(c: u32) -> bool { c >= '0' && c <= '9' }
pub fn is_ascii_lowercase(c: u32) -> bool { c >= 'a' && c <= 'z' }
pub fn is_ascii_uppercase(c: u32) -> bool { c >= 'A' && c <= 'Z' }
pub fn is_ascii_alphabetic(c: u32) -> bool { bloodclaat.rt.is_ascii_lowercase(c) || bloodclaat.rt.is_ascii_uppercase(c) }
pub fn is_ascii_alphanumeric(c: u32) -> bool { bloodclaat.rt.is_ascii_alphabetic(c) || bloodclaat.rt.is_ascii_digit(c) }
pub fn is_ascii_hexdigit(c: u32) -> bool { bloodclaat.rt.is_ascii_digit(c) || c >= 'a' && c <= 'f' || c >= 'A' && c <= 'F' }
pub fn is_ascii_punctuation(c: u32) -> bool { c > 32 && c < 127 && !bloodclaat.rt.is_ascii_alphanumeric(c) }
pub fn is_ascii_graphic(c: u32) -> bool { c > 32 && c < 127 }
pub fn is_ascii_control(c: u32) -> bool { c < 32 || c == 127 }
pub fn is_control(c: u32) -> bool { c < 32 || c >= 127 && c < 160 }
pub fn is_alphabetic(c: u32) -> bool { if c < 128 { bloodclaat.rt.is_ascii_alphabetic(c) } else { bloodclaat.rt.within(ALPHABETIC, c) } }
pub fn is_numeric(c: u32) -> bool { if c < 128 { bloodclaat.rt.is_ascii_digit(c) } else { bloodclaat.rt.within(NUMERIC, c) } }
pub fn is_alphanumeric(c: u32) -> bool { bloodclaat.rt.is_alphabetic(c) || bloodclaat.rt.is_numeric(c) }
pub fn is_lowercase(c: u32) -> bool { if c < 128 { bloodclaat.rt.is_ascii_lowercase(c) } else { bloodclaat.rt.within(LOWERCASE, c) } }
pub fn is_uppercase(c: u32) -> bool { if c < 128 { bloodclaat.rt.is_ascii_uppercase(c) } else { bloodclaat.rt.within(UPPERCASE, c) } }

pub fn to_ascii_lowercase(c: u32) -> u32 { if bloodclaat.rt.is_ascii_uppercase(c) { c + 32 } else { c } }
pub fn to_ascii_uppercase(c: u32) -> u32 { if bloodclaat.rt.is_ascii_lowercase(c) { c - 32 } else { c } }

/// The one code point `c` maps to through runs of `from, to, step, image of from`.
fn run_of(runs: [u32], c: u32) -> u32 {
    let lo: u64 = 0
    let hi = runs.len() / 4
    while lo < hi {
        let mid = (lo + hi) / 2
        let at = mid * 4
        if c < runs[at] {
            hi = mid
        } else if c > runs[at + 1] {
            lo = mid + 1
        } else {
            let step = runs[at + 2]
            if step > 1 && (c - runs[at]) % step != 0 { return c }
            return runs[at + 3] + (c - runs[at])
        }
    }
    c
}

/// Appends the case mapping of `c`, which may be up to three code points.
fn push_mapped(mut out: str, c: u32, runs: [u32], long: [u32]) {
    let i: u64 = 0
    while i < long.len() {
        if long[i] == c {
            for k in 1u64..4 { if long[i + k] != 0 { std.text.push_scalar(mut out, long[i + k]) } }
            return
        }
        i += 4
    }
    std.text.push_scalar(mut out, bloodclaat.rt.run_of(runs, c))
}

pub fn push_lowercase(mut out: str, c: u32) {
    if c < 128 { std.text.push_scalar(mut out, bloodclaat.rt.to_ascii_lowercase(c)) } else { bloodclaat.rt.push_mapped(mut out, c, LOWER_RUNS, LOWER_LONG) }
}

pub fn push_uppercase(mut out: str, c: u32) {
    if c < 128 { std.text.push_scalar(mut out, bloodclaat.rt.to_ascii_uppercase(c)) } else { bloodclaat.rt.push_mapped(mut out, c, UPPER_RUNS, UPPER_LONG) }
}

fn is_cased(c: u32) -> bool { if c < 128 { bloodclaat.rt.is_ascii_alphabetic(c) } else { bloodclaat.rt.within(CASED, c) } }

/// Characters the final-sigma rule looks past.
fn case_ignorable(c: u32) -> bool {
    if c < 128 { c == '\'' || c == '.' || c == ':' || c == '^' || c == '`' } else { bloodclaat.rt.within(CASE_IGNORABLE, c) }
}
"#;
