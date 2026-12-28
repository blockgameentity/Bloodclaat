//@ gap: a `&mut` over lent bytes handed to closures more than once
//! `key(is)?; value(is)?` of a reader over lent bytes, as protobuf's `read_map_template`: Blood takes the reader for lent
//! to the closure from then on.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn next(&mut self) -> Option<u8> {
        let b = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(b)
    }
}

fn entries(r: &mut Reader, mut key: impl FnMut(u8, &mut Reader) -> Option<()>, mut value: impl FnMut(u8, &mut Reader) -> Option<()>) -> Option<()> {
    while let Some(tag) = r.next() {
        match tag {
            1 => key(tag, r)?,
            2 => value(tag, r)?,
            _ => {
                r.next()?;
            }
        }
    }
    Some(())
}

fn main() {
    let bytes = [1u8, 7, 2, 8, 3, 0, 2, 9];
    let mut r = Reader { bytes: &bytes, at: 0 };
    let (mut keys, mut values) = (0u32, 0u32);
    let done = entries(
        &mut r,
        |_, r| {
            keys += r.next()? as u32;
            Some(())
        },
        |_, r| {
            values += r.next()? as u32;
            Some(())
        },
    );
    println!("{:?} {} {}", done, keys, values);
}
