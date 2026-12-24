use std::borrow::Cow;

fn kind(c: &Cow<str>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "lent",
        Cow::Owned(_) => "own",
    }
}

fn words<'a>(parts: &[&'a str]) -> Cow<'a, str> {
    let mut all = Cow::Borrowed("");
    for &p in parts {
        all += p;
    }
    all
}

pub fn run() -> String {
    let mut out = String::new();
    for parts in [&[""][..0], &[""][..], &["a"][..], &["a", "b"][..]] {
        let w = words(parts);
        out.push_str(&format!("{}={};", w, kind(&w)));
    }
    let mut c: Cow<str> = Cow::Borrowed("x");
    c.to_mut().push('y');
    out.push_str(&format!("{}={};", c, kind(&c)));
    let mut d: Cow<str> = Cow::Borrowed("q");
    d += "";
    out.push_str(&format!("{}={}", d, kind(&d)));
    out
}
