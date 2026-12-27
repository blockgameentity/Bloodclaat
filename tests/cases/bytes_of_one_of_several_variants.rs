// The bytes that one of several variants holds, some as text and some as a list, as der-parser's `as_slice`.
#[derive(Clone, Debug)]
struct Bits<'a> {
    data: &'a [u8],
}

#[derive(Clone, Debug)]
enum Content<'a> {
    Boolean(bool),
    Integer(&'a [u8]),
    BitString(u8, Bits<'a>),
    OctetString(&'a [u8]),
    Printable(&'a str),
    Utf8(&'a str),
    Unknown(Bits<'a>),
}

impl<'a> Content<'a> {
    fn as_slice(&self) -> Result<&'a [u8], String> {
        match *self {
            Content::Printable(s) | Content::Utf8(s) => Ok(s.as_ref()),
            Content::Integer(s) | Content::BitString(_, Bits { data: s }) | Content::OctetString(s) => Ok(s),
            Content::Unknown(ref any) => Ok(any.data),
            _ => Err("no bytes".to_string()),
        }
    }
}

#[derive(Clone, Debug)]
struct Object<'a> {
    tag: u8,
    content: Content<'a>,
}

impl<'a> Object<'a> {
    fn as_slice(&self) -> Result<&'a [u8], String> { self.content.as_slice() }
}

fn main() {
    let data = vec![1u8, 2, 3];
    let all = [
        Content::Boolean(true),
        Content::Integer(&data),
        Content::BitString(3, Bits { data: &data[1..] }),
        Content::OctetString(&data[2..]),
        Content::Printable("ab"),
        Content::Utf8("é"),
        Content::Unknown(Bits { data: &data[..1] }),
    ];
    for one in &all {
        println!("{:?}", one.as_slice());
        if let Content::Boolean(b) = one { println!("{b}"); }
        if let Content::BitString(n, _) = one { println!("{n}"); }
    }
    let whole = Object { tag: 4, content: Content::OctetString(&data) };
    println!("{} {:?} {}", whole.tag, whole.as_slice(), whole.clone().as_slice().unwrap().len());
}
