//! The bytes of what a `Deref` to `str` answers, as clap's `AsRef<[u8]> for Str`.

struct Name {
    name: String,
}

impl Name {
    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::ops::Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

fn count<T: AsRef<[u8]>>(t: &T) -> usize {
    t.as_ref().len()
}

pub fn run() -> String {
    let n = Name { name: "abc".to_string() };
    let b: &[u8] = n.as_ref();
    format!("{} {:?} {}", b.len(), b, count(&n))
}
