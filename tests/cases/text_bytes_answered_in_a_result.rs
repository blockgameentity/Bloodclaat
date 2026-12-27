// The bytes of a text that an arm binds, answered in a `Result` beside those of a slice: der-parser's as_slice.
#[derive(Debug, PartialEq)]
pub enum Fault { Kind }

pub struct Any<'a> { data: &'a [u8] }
pub enum Content<'a> {
    Number(u32),
    Text(&'a str),
    Other(&'a str),
    Octets(&'a [u8]),
    Unknown(Any<'a>),
}

impl<'a> Content<'a> {
    pub fn as_slice(&self) -> Result<&'a [u8], Fault> {
        match *self {
            Content::Text(s) | Content::Other(s) => Ok(s.as_ref()),
            Content::Octets(s) => Ok(s),
            Content::Unknown(ref any) => Ok(any.data),
            _ => Err(Fault::Kind),
        }
    }
    pub fn first(&self) -> Option<&'a [u8]> {
        match *self {
            Content::Text(s) => Some(s.as_bytes()),
            Content::Octets(s) => Some(s),
            _ => None,
        }
    }
}
pub struct Object<'a> { content: Content<'a> }
impl<'a> Object<'a> {
    pub fn as_slice(&self) -> Result<&'a [u8], Fault> { self.content.as_slice() }
}

pub fn run() -> String {
    let data = vec![1u8, 2, 3];
    let text = String::from("abc");
    let all = [Content::Text(&text), Content::Other("z"), Content::Octets(&data[1..]), Content::Unknown(Any { data: &data }), Content::Number(4)];
    let mut out = String::new();
    for c in all {
        let first = c.first().map(|x| x.len());
        let held = Object { content: c };
        out += &format!("{:?} {:?}; ", held.as_slice(), first);
        if let Content::Number(n) = held.content { out += &format!("{n} "); }
    }
    out
}
