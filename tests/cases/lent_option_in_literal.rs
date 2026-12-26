//! `x.as_ref()` as a field of a struct literal, which lends what the place holds.

#[derive(Debug)]
struct Blob {
    hash: String,
    size: u64,
}

struct Event {
    name: String,
    blob: Option<Blob>,
}

struct Input<'a> {
    name: &'a str,
    blob: Option<&'a Blob>,
}

fn hashed(i: &Input<'_>) -> String {
    let mut out = i.name.to_string();
    if let Some(b) = i.blob {
        out.push_str(&b.hash);
        out.push_str(&b.size.to_string());
    }
    out
}

fn verify(e: &Event) -> String {
    hashed(&Input { name: &e.name, blob: e.blob.as_ref() })
}

fn main() {
    let mut e = Event { name: "n".into(), blob: Some(Blob { hash: "h".into(), size: 3 }) };
    println!("{} {:?}", verify(&e), e.blob);
    e.blob = None;
    println!("{} {:?}", verify(&e), e.blob);
}
