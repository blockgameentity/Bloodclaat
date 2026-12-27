// An arm of a `match` that lends what it holds, beside one that lends a parameter's part or nothing.
enum Row {
    None,
    InPlace(usize),
    Own(Vec<u8>),
}

impl Row {
    fn as_slice<'a>(&'a self, buf: &'a [u8]) -> &'a [u8] {
        match self {
            Row::None => &[],
            Row::InPlace(at) => &buf[*at..],
            Row::Own(held) => held.as_slice(),
        }
    }
}

struct Field {
    shift: u32,
    len: u32,
}

impl Field {
    fn read(&self, data: u32) -> u32 {
        (data >> self.shift) & ((1 << self.len) - 1)
    }
}

struct Decoder {
    data: Vec<u32>,
    field: Option<Field>,
}

fn with_rows<F: FnMut(&mut [u32])>(buf: &mut [u32], mut each: F) {
    for row in buf.chunks_mut(2) {
        each(row);
    }
}

impl Decoder {
    // The field handed in or, without one, the decoder's own.
    fn read(&mut self, buf: &mut [u32], field: Option<&Field>) {
        let field = match field {
            Some(f) => f,
            None => self.field.as_ref().unwrap(),
        };
        let data = &mut self.data;
        with_rows(buf, |row| {
            for pixel in row.iter_mut() {
                *pixel = field.read(data.remove(0));
            }
        });
    }
}

fn main() {
    let buf = [1u8, 2, 3, 4];
    for row in [Row::None, Row::InPlace(2), Row::Own(vec![7, 8, 9])] {
        println!("{:?}", row.as_slice(&buf));
    }
    let mut d = Decoder { data: (100..120).collect(), field: Some(Field { shift: 1, len: 3 }) };
    let mut out = [0u32; 4];
    d.read(&mut out, None);
    println!("{out:?}");
    d.read(&mut out, Some(&Field { shift: 0, len: 4 }));
    println!("{out:?} {}", d.data.len());
}
