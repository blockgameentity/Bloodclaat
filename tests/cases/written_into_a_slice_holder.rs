//! A loop that gives each of its items to a writer over a slice, as the `encode_value` of a `Vec` in `der`: Rust's writer keeps nothing of them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Length(u32);

#[derive(Debug, PartialEq)]
enum Kind {
    Overlength,
    Failed,
}

#[derive(Debug, PartialEq)]
struct Error {
    kind: Kind,
    position: Option<Length>,
}

struct SliceWriter<'a> {
    bytes: &'a mut [u8],
    failed: bool,
    position: Length,
}

impl<'a> SliceWriter<'a> {
    fn new(bytes: &'a mut [u8]) -> Self {
        SliceWriter { bytes, failed: false, position: Length(0) }
    }

    fn error(&mut self, kind: Kind) -> Error {
        self.failed = true;
        Error { kind, position: Some(self.position) }
    }

    fn write(&mut self, slice: &[u8]) -> Result<(), Error> {
        if self.failed {
            return Err(self.error(Kind::Failed));
        }
        for byte in slice {
            let at = self.position.0 as usize;
            if at >= self.bytes.len() {
                return Err(self.error(Kind::Overlength));
            }
            self.bytes[at] = *byte;
            self.position = Length(self.position.0 + 1);
        }
        Ok(())
    }
}

struct Octets {
    inner: Vec<u8>,
}

impl Octets {
    fn encode(&self, writer: &mut SliceWriter<'_>) -> Result<(), Error> {
        writer.write(&[4, self.inner.len() as u8])?;
        writer.write(&self.inner)
    }
}

fn encode_all(all: &[Octets], writer: &mut SliceWriter<'_>) -> Result<(), Error> {
    for elem in all {
        elem.encode(writer)?;
    }
    Ok(())
}

fn encode_listed(all: &Vec<Octets>, writer: &mut SliceWriter<'_>) -> Result<usize, Error> {
    let mut count = 0;
    for (i, elem) in all.iter().enumerate() {
        elem.encode(writer)?;
        count += i;
    }
    Ok(count)
}

fn main() {
    let all = vec![Octets { inner: vec![1, 2] }, Octets { inner: vec![] }, Octets { inner: vec![9, 8, 7] }];
    let mut buffer = [0u8; 12];
    let mut writer = SliceWriter::new(&mut buffer);
    println!("{:?} {:?}", encode_all(&all, &mut writer), writer.position);
    println!("{:?} {:?} {}", encode_listed(&all, &mut writer), writer.position, writer.failed);
    println!("{:?}", encode_all(&all, &mut writer));
    println!("{buffer:?}");
}
