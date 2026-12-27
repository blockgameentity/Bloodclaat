// A list is extended by a slice of a constant that a match picks, as rustls' LengthPrefixedBuffer.
pub enum Length { One, Two { max: usize }, Three(u8), Many }

pub struct Buffer<'a> { buf: &'a mut Vec<u8>, at: usize }

impl<'a> Buffer<'a> {
    fn new(l: Length, buf: &'a mut Vec<u8>) -> Self {
        let at = buf.len();
        buf.extend(match l {
            Length::One => &[0xff][..],
            Length::Two { .. } | Length::Many => &[0xff, 0xfe],
            Length::Three { .. } => &[1, 2, 3],
        });
        Self { buf, at }
    }
}

pub fn run() -> String {
    let mut v = vec![7u8];
    let mut ats = vec![];
    for l in [Length::One, Length::Two { max: 3 }, Length::Three(4), Length::Many] {
        if let Length::Two { max } = &l { ats.push(*max); }
        if let Length::Three(n) = &l { ats.push(*n as usize); }
        let b = Buffer::new(l, &mut v);
        b.buf.push(0);
        ats.push(b.at);
    }
    format!("{v:?} {ats:?}")
}
