use std::borrow::Cow;

fn upper(s: &str) -> Cow<'_, str> {
    if s.chars().all(|c| c.is_uppercase()) { Cow::Borrowed(s) } else { Cow::Owned(s.to_uppercase()) }
}

fn lossy(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    matches!(text, Cow::Borrowed(_))
}

fn made(n: u32) -> Cow<'static, str> {
    match n {
        0 => "lent".into(),
        1 => String::from("own").into(),
        2 => Cow::from("from"),
        _ => Default::default(),
    }
}

fn take(s: &str) -> usize {
    s.len()
}

pub fn run() -> String {
    let mut out = String::new();
    out.push_str(&format!("{} {};", lossy(b"good"), lossy(b"b\xffd")));
    for n in 0..4 {
        let c = made(n);
        out.push_str(&format!("{}{} {} {};", matches!(c, Cow::Borrowed(_)), take(&c), c, c == "own"));
    }
    for text in ["ABC", "abc"] {
        let a = upper(text);
        let b = a.clone();
        out.push_str(&format!("{} {} {:?} {};", !matches!(a, Cow::Borrowed(_)), a.len(), b, a));
        match a {
            Cow::Borrowed(s) => out.push_str(&format!("same {s};")),
            Cow::Owned(s) => out.push_str(&format!("made {s};")),
        }
        if let Cow::Owned(s) = &b {
            out.push_str(&format!("owned {};", s.len()));
        }
        let kept: String = b.into_owned();
        out.push_str(&kept);
    }
    out
}
