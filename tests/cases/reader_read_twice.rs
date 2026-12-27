// An `Option<&mut Reader>` that a function opens and reads through in two steps.
#[derive(Debug)]
pub struct Reader<'a> { input: &'a [u8], at: usize }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tag { Zero = 0xa0, One = 0xa1 }
impl From<Tag> for u8 { fn from(t: Tag) -> u8 { t as u8 } }

impl<'a> Reader<'a> {
    pub fn new(input: &'a [u8]) -> Self { Reader { input, at: 0 } }
    pub fn peek(&self, b: u8) -> bool { self.input.get(self.at) == Some(&b) }
    pub fn at_end(&self) -> bool { self.at == self.input.len() }
    pub fn read_byte(&mut self) -> Result<u8, String> { let b = *self.input.get(self.at).ok_or("end")?; self.at += 1; Ok(b) }
    pub fn read(&mut self, n: usize) -> Result<&'a [u8], String> { let to = self.at + n; if to > self.input.len() { return Err("short".into()); } let r = &self.input[self.at..to]; self.at = to; Ok(r) }
}

fn expect<'b>(r: &mut Reader<'b>, tag: Tag) -> Result<&'b [u8], String> { if r.read_byte()? != u8::from(tag) { return Err("tag".into()); } let n = r.read_byte()? as usize; r.read(n) }

fn names(constraints: Option<&mut Reader<'_>>, spent: &mut u32) -> Result<(), String> {
    let constraints = match constraints { Some(input) => input, None => return Ok(()) };
    fn subtrees<'b>(inner: &mut Reader<'b>, tag: Tag) -> Result<Option<&'b [u8]>, String> { if !inner.peek(tag.into()) { return Ok(None); } expect(inner, tag).map(Some) }
    let permitted = subtrees(constraints, Tag::Zero)?;
    let excluded = subtrees(constraints, Tag::One)?;
    *spent += permitted.map_or(0, |p| p.len() as u32) * 10 + excluded.map_or(0, |p| p.len() as u32);
    if excluded == Some(&[7]) { Err("excluded".into()) } else { Ok(()) }
}

fn basic(input: Option<&mut Reader<'_>>, count: usize) -> Result<bool, String> {
    let (ca, len) = match input {
        Some(input) => {
            let ca = input.read_byte()? == 1;
            let len = if !input.at_end() { Some(input.read_byte()? as usize) } else { None };
            (ca, len)
        }
        None => (false, None),
    };
    match (ca, len) { (true, Some(n)) if count > n => Err(format!("{count} over {n}")), _ => Ok(ca) }
}

fn run() -> String {
    let mut out = String::new();
    let mut spent = 0;
    for bytes in [&[0xa0, 2, 5, 6, 0xa1, 1, 8][..], &[0xa1, 1, 7], &[0xa0, 9], &[]] {
        let mut r = Reader::new(bytes);
        out += &format!("{:?} {} ", names(Some(&mut r), &mut spent), r.at);
    }
    let mut r = Reader::new(&[1, 2, 9]);
    out += &format!("{:?} {} {:?} ", basic(Some(&mut r), 3), r.at, basic(None, 1));
    format!("{out}{:?} {spent}", names(None, &mut spent))
}

fn main() { println!("{}", run()); }
