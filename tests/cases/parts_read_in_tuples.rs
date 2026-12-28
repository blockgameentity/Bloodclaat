// Two parts read one after the other from a reader over lent bytes, each a tuple struct around them or what a
// method of such a part answers, as ring reads the numbers of a signature and of a public key.
#[derive(Debug)]
struct End;

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

#[derive(Clone, Copy)]
struct Input<'a> {
    value: &'a [u8],
}

#[derive(Clone, Copy)]
struct Positive<'a>(Input<'a>);

impl<'a> Reader<'a> {
    fn read_bytes(&mut self, count: usize) -> Result<Input<'a>, End> {
        let value = self.bytes.get(self.at..self.at + count).ok_or(End)?;
        self.at += count;
        Ok(Input { value })
    }
}

impl<'a> Positive<'a> {
    fn as_input(&self) -> Input<'a> {
        Input { value: &self.0.value[1..] }
    }
}

fn positive<'a>(input: &mut Reader<'a>) -> Result<Positive<'a>, End> {
    let len = input.read_bytes(1)?.value[0] as usize;
    let value = input.read_bytes(len)?;
    if len == 0 { Err(End) } else { Ok(Positive(value)) }
}

fn key<'a>(input: &mut Reader<'a>) -> Result<(Positive<'a>, Positive<'a>), End> {
    let n = positive(input)?;
    let e = positive(input)?;
    Ok((n, e))
}

fn signature<'a>(input: &mut Reader<'a>) -> Result<(Input<'a>, Input<'a>), End> {
    let r = positive(input)?.as_input();
    let s = positive(input)?.as_input();
    Ok((r, s))
}

fn main() {
    let good = vec![3u8, 0, 7, 8, 2, 0, 9];
    let mut reader = Reader { bytes: &good, at: 0 };
    if let Ok((n, e)) = key(&mut reader) { println!("{:?} {:?}", n.0.value, e.0.value) }
    let mut reader = Reader { bytes: &good, at: 0 };
    if let Ok((r, s)) = signature(&mut reader) { println!("{:?} {:?}", r.value, s.value) }
    let long = vec![1u8, 1, 1, 1, 9];
    let mut reader = Reader { bytes: &long, at: 0 };
    println!("{} {}", key(&mut reader).is_err(), reader.at);
}
