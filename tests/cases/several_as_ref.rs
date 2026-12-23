// A type with `AsRef` of two targets: the one asked for is called.
struct Name {
    bytes: Vec<u8>,
    text: String,
}

impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.text
    }
}

impl Name {
    fn text(&self) -> &str {
        self.as_ref()
    }
    fn bytes(&self) -> &[u8] {
        self.as_ref()
    }
}

fn main() {
    let n = Name { bytes: vec![1, 2], text: "three".to_string() };
    println!("{} {:?}", n.text(), n.bytes());
}
