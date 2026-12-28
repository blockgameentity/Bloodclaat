//! A trait's method that answers a part of the buffer it is given, or an error: the error goes on by `?` where the part does not.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Full,
    Incomplete { expected: usize, actual: usize },
}

#[derive(Clone, Copy, Debug)]
struct Error {
    kind: Kind,
    position: Option<usize>,
}

type Answer<T> = Result<T, Error>;

struct Writer<'a> {
    bytes: &'a mut [u8],
    at: usize,
}

impl<'a> Writer<'a> {
    fn new(bytes: &'a mut [u8]) -> Self {
        Writer { bytes, at: 0 }
    }

    fn write(&mut self, more: &[u8]) -> Answer<()> {
        if self.at + more.len() > self.bytes.len() {
            return Err(Error { kind: Kind::Full, position: Some(self.at) });
        }
        self.bytes[self.at..self.at + more.len()].copy_from_slice(more);
        self.at += more.len();
        Ok(())
    }

    fn finish(self) -> Answer<&'a [u8]> {
        let at = self.at;
        self.bytes.get(..at).ok_or(Error { kind: Kind::Full, position: None })
    }
}

trait Encode {
    fn encoded_len(&self) -> Answer<usize>;

    fn encode(&self, writer: &mut Writer<'_>) -> Answer<()>;

    fn encode_to_slice<'a>(&self, buf: &'a mut [u8]) -> Answer<&'a [u8]> {
        let mut writer = Writer::new(buf);
        self.encode(&mut writer)?;
        writer.finish()
    }

    fn encode_to_vec(&self, buf: &mut Vec<u8>) -> Answer<usize> {
        let expected = self.encoded_len()?;
        let start = buf.len();
        buf.resize(start + expected, 0);
        let actual = self.encode_to_slice(&mut buf[start..])?.len();
        if expected != actual {
            return Err(Error { kind: Kind::Incomplete { expected, actual }, position: None });
        }
        Ok(actual)
    }
}

struct Tag(u8);

impl Encode for Tag {
    fn encoded_len(&self) -> Answer<usize> {
        Ok(1)
    }

    fn encode(&self, writer: &mut Writer<'_>) -> Answer<()> {
        writer.write(&[self.0])
    }
}

/// Says a length of its own, right or not.
struct Text {
    said: usize,
    text: String,
}

impl Encode for Text {
    fn encoded_len(&self) -> Answer<usize> {
        Ok(self.said)
    }

    fn encode(&self, writer: &mut Writer<'_>) -> Answer<()> {
        writer.write(self.text.as_bytes())
    }
}

fn main() {
    let mut buf = vec![9];
    println!("{:?} {buf:?}", Tag(7).encode_to_vec(&mut buf));
    for said in [2, 1, 3] {
        let answer = Text { said, text: "ab".to_string() }.encode_to_vec(&mut buf);
        println!("{answer:?} {buf:?}");
        if let Err(e) = answer {
            println!("{}", e.kind == Kind::Full);
        }
    }
}
