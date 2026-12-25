struct Stripped<'s> {
    bytes: &'s [u8],
    at: usize,
}

impl<'s> Stripped<'s> {
    fn new(data: &'s str) -> Self {
        Stripped { bytes: data.as_bytes(), at: 0 }
    }
    fn next(&mut self) -> Option<u8> {
        let b = self.bytes.get(self.at).copied();
        self.at += 1;
        b
    }
}

fn strip(data: &str) -> Stripped<'_> {
    Stripped::new(data)
}

pub fn run() -> String {
    let text = String::from("ab");
    let mut s = strip(&text);
    let mut out = String::new();
    while let Some(b) = s.next() {
        out += &format!("{b};");
    }
    out
}
