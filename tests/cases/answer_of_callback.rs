//! A slice that a function argument answers, kept in what the caller answers, beside an error of
//! its own: the shape of serde_json's `parse_str_bytes`.
struct Error {
    why: String,
}

enum Reference<'b, 'c, T: ?Sized> {
    Borrowed(&'b T),
    Copied(&'c T),
}

struct Read<'a> {
    slice: &'a [u8],
    index: usize,
}

impl<'a> Read<'a> {
    fn parse<'s, T, F>(&'s mut self, scratch: &'s mut Vec<u8>, result: F) -> Result<Reference<'a, 's, T>, Error>
    where
        T: ?Sized + 's,
        F: for<'f> FnOnce(&'s Self, &'f [u8]) -> Result<&'f T, Error>,
    {
        let start = self.index;
        while self.index < self.slice.len() && self.slice[self.index] != b'"' {
            if self.slice[self.index] == b'\\' {
                scratch.extend_from_slice(&self.slice[start..self.index]);
                scratch.push(b'!');
                self.index = self.slice.len();
                return result(self, scratch).map(Reference::Copied);
            }
            self.index += 1;
        }
        let borrowed = &self.slice[start..self.index];
        self.index += 1;
        result(self, borrowed).map(Reference::Borrowed)
    }

    fn raw<'s>(&'s mut self, scratch: &'s mut Vec<u8>) -> Result<Reference<'a, 's, [u8]>, Error> {
        self.parse(scratch, |_, bytes| Ok(bytes))
    }

    fn some<'s>(&'s mut self, scratch: &'s mut Vec<u8>) -> Result<Reference<'a, 's, [u8]>, Error> {
        self.parse(scratch, |read, bytes| {
            if bytes.is_empty() {
                Err(Error { why: format!("nothing before {}", read.index) })
            } else {
                Ok(bytes)
            }
        })
    }
}

fn show(found: Result<Reference<[u8]>, Error>) -> String {
    match found {
        Ok(Reference::Borrowed(bytes)) => format!("borrowed {bytes:?}"),
        Ok(Reference::Copied(bytes)) => format!("copied {bytes:?}"),
        Err(err) => format!("error {}", err.why),
    }
}

pub fn run() -> String {
    let mut out = Vec::new();
    for text in ["ab\"c", "a\\b", "\"x"] {
        let mut scratch = Vec::new();
        let mut read = Read { slice: text.as_bytes(), index: 0 };
        out.push(show(read.raw(&mut scratch)));
        let mut scratch = Vec::new();
        let mut read = Read { slice: text.as_bytes(), index: 0 };
        out.push(show(read.some(&mut scratch)));
    }
    out.join("\n")
}
