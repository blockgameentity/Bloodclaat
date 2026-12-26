//! What Blood cannot say of slices: one lent to be written behind `?`, and an empty one beside another in a tuple.
//@ gap: a copy into a slice that a call answers behind `?`
//@ gap: an empty slice beside another one in a tuple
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

pub fn run() -> String {
    let mut room = [0u8; 5];
    let mut writer = SliceWriter { bytes: &mut room, position: 0 };
    let mut line = Line { remaining: b"abcde" };
    let got = writer.write(b"abc");
    format!("{got:?} {:?}", line.take(2))
}
