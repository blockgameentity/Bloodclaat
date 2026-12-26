//! What Blood cannot say of slices: one lent to be written behind `?`. An empty one beside a list that
//! has a name is a part of that one, beside one in a field a gap.
//@ gap: an empty slice beside another one in a tuple
//@ gap: a copy into a slice that a call answers behind `?`
struct SliceWriter<'a> { bytes: &'a mut [u8], position: usize }

impl<'a> SliceWriter<'a> {
    fn reserve(&mut self, len: usize) -> Result<&mut [u8], String> {
        let end = self.position + len;
        let slice = self.bytes.get_mut(self.position..end).ok_or_else(|| format!("full at {end}"))?;
        self.position = end;
        Ok(slice)
    }

    fn write(&mut self, slice: &[u8]) -> Result<(), String> {
        self.reserve(slice.len())?.copy_from_slice(slice);
        Ok(())
    }
}

struct Line<'i> { remaining: &'i [u8] }

impl<'i> Line<'i> {
    fn take(&mut self, nbytes: usize) -> &'i [u8] {
        let (bytes, rest) = if nbytes < self.remaining.len() { self.remaining.split_at(nbytes) } else { (self.remaining, [].as_ref()) };
        self.remaining = rest;
        bytes
    }
}

// As pem reads its headers and idna splits a label.
fn headers(input: &[u8]) -> (&[u8], &[u8]) {
    match input.iter().position(|b| *b == b':') {
        Some(at) => (&input[..at], &input[at + 1..]),
        None => (&[], input),
    }
}

fn plain(label: &[u8], all: bool) -> Option<(&[u8], &[u8])> {
    if all { Some((label, &[])) } else { None }
}

pub fn run() -> String {
    let mut room = [0u8; 5];
    let mut writer = SliceWriter { bytes: &mut room, position: 0 };
    let mut line = Line { remaining: b"abcde" };
    if std::env::args().count() > 100 {
        writer.write(b"abc").unwrap();
        line.take(2);
    }
    let parts = (headers(b"a:bc"), headers(b"abc"), plain(b"xy", true), plain(b"xy", false));
    format!("{parts:?}")
}
