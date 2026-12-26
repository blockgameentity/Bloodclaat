// A list that may be borrowed, empty from the start, in an `Option` and shown: gif's frame, png's header.
use std::borrow::Cow;

#[derive(Debug, Clone, Default)]
struct Info<'a> {
    bits: Option<Cow<'a, [u8]>>,
    plain: Cow<'a, [u8]>,
}

struct Frame<'a> {
    buffer: Cow<'a, [u8]>,
    delay: u16,
}

impl Default for Frame<'_> {
    fn default() -> Self {
        Frame { buffer: Cow::Borrowed(&[]), delay: 0 }
    }
}

impl Frame<'_> {
    fn take(&mut self) -> Frame<'static> {
        let kept = std::mem::replace(&mut self.buffer, Cow::Borrowed(&[]));
        Frame { buffer: Cow::Owned(kept.into_owned()), delay: self.delay }
    }
}

fn whose(c: &Cow<[u8]>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "borrowed",
        Cow::Owned(_) => "owned",
    }
}

fn main() {
    let data = [1u8, 2, 3];
    let mut frame = Frame { buffer: Cow::Borrowed(&data), delay: 7 };
    println!("{}", whose(&frame.buffer));
    let taken = frame.take();
    println!("{:?} {} {} / {:?} {}", taken.buffer, taken.delay, whose(&taken.buffer), frame.buffer, whose(&frame.buffer));
    println!("{:?} {}", Frame::default().buffer, whose(&Frame::default().buffer));
    let info = Info { bits: Some(Cow::Borrowed(&data[1..])), plain: Cow::Owned(vec![9]) };
    println!("{:?} {:?}", info, Info::default());
    println!("{:#?}", info.bits);
}
