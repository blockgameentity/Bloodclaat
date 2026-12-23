//! `str` and `String` methods, on text where bytes and characters differ.
use std::fmt::Write;

fn searching(s: &str) -> String {
    let mut o = String::new();
    write!(o, "{:?} {:?} {:?} {:?} ", s.find('l'), s.rfind('l'), s.find("wö"), s.rfind("zz")).unwrap();
    write!(o, "{:?} {:?} {:?} ", s.find(char::is_whitespace), s.rfind(|c: char| !c.is_ascii()), s.find(['x', 'ö'])).unwrap();
    write!(o, "{} {} {} {} ", s.contains('é'), s.starts_with('h'), s.ends_with("ld"), s.contains(char::is_uppercase)).unwrap();
    write!(o, "{:?} {:?} {:?} ", "aaa".find("aa"), "aaa".rfind("aa"), "".find("")).unwrap();
    write!(o, "{:?} {:?}", s.char_indices().collect::<Vec<_>>(), s.chars().rev().collect::<String>()).unwrap();
    o
}

fn splitting(s: &str) -> String {
    let mut o = String::new();
    write!(o, "{:?}", s.split(',').collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", s.rsplit(',').collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", s.splitn(3, ',').collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", s.rsplitn(2, ',').collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", s.split_terminator(',').collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", s.split_inclusive(',').collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", s.split("").collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", "aaaa a".split("aa").collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", "aaa".rsplit("aa").collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", "a1b22c".split(|c: char| c.is_ascii_digit()).collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", "a-b_c".split(['-', '_']).collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", " \u{a0}two\u{3000} wörds \n".split_whitespace().collect::<Vec<_>>()).unwrap();
    write!(o, "{:?}", "one\r\ntwo\n\nthree\r".lines().collect::<Vec<_>>()).unwrap();
    write!(o, "{:?} {:?} {:?}", "k=v=w".split_once('='), "k=v=w".rsplit_once("="), s.split_once(';')).unwrap();
    write!(o, "{:?}", "abXcdXe".match_indices('X').collect::<Vec<_>>()).unwrap();
    let mut parts = s.split(',');
    write!(o, " {:?} {:?} {}", parts.next(), parts.next(), s.split(',').filter(|p| !p.is_empty()).count()).unwrap();
    for (i, word) in "x yy zzz".split(' ').enumerate() {
        write!(o, " {i}{word}").unwrap();
    }
    o
}

fn trimming() -> String {
    let s = " \u{2003}\t héllo \u{85}\u{a0}";
    let mut o = String::new();
    write!(o, "[{}][{}][{}]", s.trim(), s.trim_start(), s.trim_end()).unwrap();
    write!(o, "[{}][{}]", "xxabcxx".trim_matches('x'), "123abc123".trim_start_matches(char::is_numeric)).unwrap();
    write!(o, "[{}][{}]", "ababcab".trim_start_matches("ab"), "cababab".trim_end_matches("ab")).unwrap();
    write!(o, "{:?}{:?}{:?}", "prefix".strip_prefix("pre"), "prefix".strip_suffix("pre"), "écrit".strip_prefix('é')).unwrap();
    o
}

fn building() -> String {
    let mut s = String::with_capacity(8);
    s += "ab";
    s.push('é');
    s.push_str("cd");
    let t = s.clone() + "!" + &s;
    let popped = s.pop();
    s.insert(2, 'ß');
    s.insert_str(0, "<<");
    let removed = s.remove(4);
    let tail = s.split_off(3);
    let mut u = "Hello".to_owned();
    u.truncate(9);
    u.truncate(4);
    let mut v = u.clone();
    v.clear();
    format!(
        "{s} {t} {popped:?} {removed} {tail} {u} {v:?} {} {} {} {}",
        "ab".repeat(3),
        "a.b.c".replace('.', "::"),
        "ab".replace("", "-"),
        "aaaa".replacen('a', "b", 2)
    )
}

fn cases() -> String {
    let s = "ÅbC ΟΔΟΣ ΣΑΣ İ ß";
    format!(
        "{} {} {} {} {}",
        s.to_lowercase(),
        s.to_uppercase(),
        s.to_ascii_lowercase(),
        s.to_ascii_uppercase(),
        "AbC".eq_ignore_ascii_case("aBc")
    )
}

fn parsing() -> String {
    let mut o = String::new();
    for t in ["0", "-0", "+7", "-129", "128", "255", "256", "", "+", "-", " 1", "12a", "99999999999999999999x"] {
        write!(o, "{t}:{:?},{:?} ", t.parse::<u8>(), t.parse::<i8>()).unwrap();
    }
    for t in ["-9223372036854775808", "9223372036854775808", "18446744073709551615"] {
        write!(o, "{:?},{:?} ", t.parse::<i64>(), t.parse::<u64>()).unwrap();
    }
    for t in ["1.5", "-inf", "NaN", ".5", "5.", "", ".", "1e400", "x"] {
        match t.parse::<f64>() {
            Ok(x) => write!(o, "{x} ").unwrap(),
            Err(e) => write!(o, "{e}/{e:?} ").unwrap(),
        }
    }
    write!(o, "{:?} {:?} ", "true".parse::<bool>(), "yes".parse::<bool>()).unwrap();
    write!(o, "{:?} {:?} {:?} ", "é".parse::<char>(), "".parse::<char>(), "ab".parse::<char>()).unwrap();
    write!(o, "{:?} {:?} ", usize::from_str_radix("ff", 16), i32::from_str_radix("-102", 2)).unwrap();
    let e = "x".parse::<i32>().unwrap_err();
    write!(o, "{e} | {}", "".parse::<u32>().unwrap_err().to_string()).unwrap();
    o
}

fn bytes() -> String {
    let s = "hé";
    let b = s.as_bytes();
    let mut o = format!("{b:?} {} {} ", b.len(), s.len());
    write!(o, "{:?} ", std::str::from_utf8(b)).unwrap();
    for bad in [&[97u8, 0xff, 98][..], &[0xe2, 0x82], &[0xed, 0xa0, 0x80], &[0xc0, 0x80], &[0xf0, 0x90, 0x41]] {
        match std::str::from_utf8(bad) {
            Ok(t) => o.push_str(t),
            Err(e) => write!(o, "{e} {e:?} {} ", e.valid_up_to()).unwrap(),
        }
        write!(o, "{:?} ", String::from_utf8_lossy(bad)).unwrap();
    }
    write!(o, "{:?}", String::from_utf8(vec![104, 105])).unwrap();
    o
}

fn reversed(s: &str) -> String {
    let mut words: Vec<&str> = s.split(' ').collect();
    words.reverse();
    let up: String = s.chars().rev().map(|c| c.to_ascii_uppercase()).collect();
    let h = s.as_bytes().iter().fold(5381u32, |h, b| h.wrapping_mul(33) ^ *b as u32);
    let pairs: Result<Vec<(String, i64)>, String> = Err("no".to_owned());
    let why = pairs.unwrap_err();
    format!("{words:?} {up} {h} {why} {:?}", s.char_indices().nth(2))
}

fn pick(s: &str) -> std::borrow::Cow<'_, str> {
    if s.len() > 2 { std::borrow::Cow::Borrowed(s) } else { std::borrow::Cow::Owned(s.repeat(2)) }
}

fn borrowed() -> String {
    let a = pick("abc");
    format!("{} {a} {} {}", a.len(), pick("é").into_owned(), pick("x").to_uppercase())
}

fn pieces() -> String {
    let s = "héllo";
    let n = 2;
    let small: Result<u8, _> = u8::try_from(300u32);
    let bad = char::try_from(0xd800u32);
    let below: Result<u32, _> = u32::try_from(-1i64);
    let zero = std::num::NonZeroU32::try_from(0u32).unwrap_err();
    let below = format!("{below:?} {zero:?} {zero}");
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {small:?} {} {bad:?} {} {:?} {:?} {below}",
        s.get(0..n), s.get(0..3), s.get(3..), s.get(9..), s.get(..6), s.get(..=1),
        small.clone().unwrap_err(), bad.clone().unwrap_err(), 1..4u8, Some(-2i32..5)
    )
}

pub fn run() -> String {
    format!(
        "{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
        reversed("héllo wörld"),
        searching("héllo wörld"),
        splitting("a,bé,,c,"),
        trimming(),
        building(),
        cases(),
        parsing(),
        bytes(),
        borrowed(),
        pieces()
    )
}
