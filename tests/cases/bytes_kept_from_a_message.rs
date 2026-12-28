//! A conversion from a message over borrowed bytes, by value and by reference: the answer keeps the bytes, not the message.
#[derive(Debug)]
enum Failed {
    Short(usize),
    Tag(u8),
}

struct Any<'a> {
    tag: u8,
    data: &'a [u8],
}

trait Cut<'a>: Sized {
    fn cut(bytes: &'a [u8]) -> Result<(&'a [u8], Self), Failed>;
}

#[derive(Debug)]
struct Name<'a> {
    text: &'a [u8],
}

impl<'a> Cut<'a> for Name<'a> {
    fn cut(bytes: &'a [u8]) -> Result<(&'a [u8], Self), Failed> {
        if bytes.len() < 2 {
            return Err(Failed::Short(bytes.len()));
        }
        let (text, rest) = bytes.split_at(2);
        Ok((rest, Name { text }))
    }
}

#[derive(Debug)]
struct Pair<'a> {
    first: Name<'a>,
    second: Name<'a>,
}

impl<'a> TryFrom<Any<'a>> for Pair<'a> {
    type Error = Failed;

    fn try_from(any: Any<'a>) -> Result<Self, Self::Error> {
        Self::try_from(&any)
    }
}

impl<'a, 'b> TryFrom<&'b Any<'a>> for Pair<'a> {
    type Error = Failed;

    fn try_from(any: &'b Any<'a>) -> Result<Self, Self::Error> {
        if any.tag != 0x30 {
            return Err(Failed::Tag(any.tag));
        }
        let (rest, first) = Name::cut(any.data)?;
        let (_, second) = Name::cut(rest)?;
        Ok(Pair { first, second })
    }
}

fn read(tag: u8, data: &[u8]) -> Result<Pair<'_>, Failed> {
    Pair::try_from(Any { tag, data })
}

fn main() {
    let bytes = [1, 2, 3, 4, 5];
    println!("{:?}", read(0x30, &bytes));
    println!("{:?}", read(0x30, &bytes[..3]));
    println!("{:?}", read(2, &bytes));
    match read(0x30, &bytes[1..]) {
        Ok(pair) => println!("{:?} {:?}", pair.first.text, pair.second.text),
        Err(e) => println!("{e:?}"),
    }
}
