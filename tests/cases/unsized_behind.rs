// A reference to a `?Sized` parameter that no trait bounds, inside another type, as in
// serde_json's `parse_str_bytes` and `Reference<T>`, used for `str` and for bytes.
struct Source {
    text: Vec<u8>,
    at: usize,
}

enum Reference<'a, T: ?Sized + 'a> {
    Borrowed(&'a T),
    Missing,
}

impl Source {
    fn take<'a, T, F>(&'a mut self, n: usize, read: F) -> Reference<'a, T>
    where
        T: ?Sized + 'a,
        F: FnOnce(&'a [u8]) -> Option<&'a T>,
    {
        let from = self.at;
        self.at += n;
        match read(&self.text[from..self.at]) {
            Some(found) => Reference::Borrowed(found),
            None => Reference::Missing,
        }
    }

    fn word(&mut self) {
        match self.take(3, as_text) {
            Reference::Borrowed(word) => println!("{word}"),
            Reference::Missing => println!("missing"),
        }
    }

    fn bytes(&mut self) {
        match self.take(2, |b| Some(b)) {
            Reference::Borrowed(bytes) => println!("{bytes:?}"),
            Reference::Missing => println!("missing"),
        }
    }
}

fn as_text(bytes: &[u8]) -> Option<&str> {
    std::str::from_utf8(bytes).ok()
}

fn main() {
    let mut source = Source { text: b"abcde".to_vec(), at: 0 };
    source.word();
    source.bytes();
}
