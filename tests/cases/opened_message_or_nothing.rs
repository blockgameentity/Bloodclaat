// A message opened out of a buffer it borrows, counted and handed on, dropped or refused, as rustls'
// `RecordLayer::decrypt_incoming`; and spans of one that are found again after its parts were moved together.
use std::ops::Range;

#[derive(Debug, PartialEq)]
enum Error { Decrypt, Other(u8) }
struct Sealed<'a> { typ: u8, payload: &'a mut [u8] }
#[derive(Debug)]
struct Plain<'a> { typ: u8, payload: &'a [u8] }
#[derive(Debug)]
struct Opened<'a> { late: bool, plain: Plain<'a> }
impl<'a> Sealed<'a> { fn into_plain(self) -> Plain<'a> { Plain { typ: self.typ, payload: self.payload } } }

struct Xor(u8);
impl Xor {
    fn open<'a>(&mut self, m: Sealed<'a>, seq: u64) -> Result<Plain<'a>, Error> {
        if m.payload.len() < 2 { return Err(Error::Decrypt); }
        if m.typ == 9 { return Err(Error::Other(9)); }
        self.0 = self.0.wrapping_add(m.payload[0] ^ seq as u8);
        Ok(m.into_plain())
    }
}
struct Layer { opener: Xor, active: bool, seq: u64, opened: bool, trial: usize }
impl Layer {
    fn doing_trial(&mut self, len: usize) -> bool { if self.trial >= len { self.trial -= len; true } else { false } }
    fn incoming<'a>(&mut self, m: Sealed<'a>) -> Result<Option<Opened<'a>>, Error> {
        if !self.active { return Ok(Some(Opened { late: false, plain: m.into_plain() })); }
        let late = self.seq == 1;
        let len = m.payload.len();
        match self.opener.open(m, self.seq) {
            Ok(plain) => {
                self.seq += 1;
                if !self.opened { self.opened = true; }
                Ok(Some(Opened { late, plain }))
            }
            Err(Error::Decrypt) if self.doing_trial(len) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

struct Buffer<'b> { bytes: &'b mut [u8] }
struct Delocator<'b> { slice: &'b [u8] }
struct Locator { start: usize }
impl<'b> Delocator<'b> {
    fn slice_from(&self, r: &Range<usize>) -> &'b [u8] { self.slice.get(r.clone()).unwrap() }
    fn locator(self) -> Locator { Locator { start: self.slice.len() } }
}
impl<'b> Buffer<'b> {
    fn copy_within(&mut self, from: Range<usize>, to: Range<usize>) { self.bytes.copy_within(from, to.start) }
    fn delocator(self) -> Delocator<'b> { Delocator { slice: self.bytes } }
}
struct Parts<'a> { rest: &'a [u8], locator: Locator }
impl<'a> Parts<'a> { fn new(plain: Plain<'a>, locator: Locator) -> Self { Parts { rest: plain.payload, locator } } }
impl Iterator for Parts<'_> {
    type Item = (usize, u8);
    fn next(&mut self) -> Option<(usize, u8)> { let (b, rest) = self.rest.split_first()?; self.rest = rest; Some((self.locator.start, *b)) }
}
struct Spans { spans: Vec<(usize, u8)> }
impl Spans {
    fn join(&mut self, mut first: Range<usize>, second: Range<usize>, mut whole: Buffer<'_>) {
        let len = second.len();
        let target = Range { start: first.end, end: first.end + len };
        whole.copy_within(second, target);
        let delocator = whole.delocator();
        first.end += len;
        let plain = Plain { typ: 1, payload: delocator.slice_from(&first) };
        for (i, span) in Parts::new(plain, delocator.locator()).enumerate() { self.spans.insert(i, span); }
    }
}

fn main() {
    let mut layer = Layer { opener: Xor(1), active: false, seq: 0, opened: false, trial: 1 };
    let mut bytes = [1u8, 2, 3, 4];
    println!("{:?}", layer.incoming(Sealed { typ: 1, payload: &mut bytes }));
    layer.active = true;
    println!("{:?}", layer.incoming(Sealed { typ: 1, payload: &mut bytes }));
    println!("{:?} {}", layer.incoming(Sealed { typ: 2, payload: &mut bytes[1..] }), layer.opened);
    println!("{:?}", layer.incoming(Sealed { typ: 2, payload: &mut bytes[..1] }).map(|o| o.is_none()));
    println!("{:?}", layer.incoming(Sealed { typ: 2, payload: &mut bytes[..1] }).err());
    println!("{:?} {}", layer.incoming(Sealed { typ: 9, payload: &mut bytes }).err(), layer.seq);
    let mut buffer = [1u8, 2, 0, 0, 5, 6];
    let mut spans = Spans { spans: vec![(0, 0)] };
    spans.join(0..2, 4..6, Buffer { bytes: &mut buffer });
    println!("{:?} {buffer:?}", spans.spans);
}
