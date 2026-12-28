//@ gap: call through a closure value
// A parser of the program's own whose method is a gap, as x509-parser's X509ExtensionParser: what calls it still names the function that
// the method would be.
#[derive(Debug, PartialEq)]
struct Short;

trait Parser<I, O, E> {
    fn parse(&mut self, input: I) -> Result<(I, O), E>;
}

fn defined<'a, T, F>(f: F) -> impl FnMut(&'a [u8]) -> Result<(&'a [u8], T), Short>
where
    F: Fn(&'a [u8], u8) -> Result<(&'a [u8], T), Short>,
{
    move |i| if i.is_empty() { Err(Short) } else { f(&i[1..], i[0]) }
}

#[derive(Debug)]
struct Extension<'a> {
    value: &'a [u8],
    deep: bool,
}

struct ExtensionParser {
    deep: bool,
}

impl<'a> Parser<&'a [u8], Extension<'a>, Short> for ExtensionParser {
    fn parse(&mut self, input: &'a [u8]) -> Result<(&'a [u8], Extension<'a>), Short> {
        defined(|i, n| {
            if i.len() < n as usize {
                return Err(Short);
            }
            let (value, rest) = i.split_at(n as usize);
            Ok((rest, Extension { value, deep: self.deep }))
        })(input)
    }
}

fn from_der(i: &[u8]) -> Result<(&[u8], Extension<'_>), Short> {
    ExtensionParser { deep: true }.parse(i)
}

fn main() {
    println!("{:?} {:?}", from_der(&[2, 5, 6, 7]), from_der(&[]));
}
