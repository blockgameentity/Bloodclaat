// An `Option<&mut Reader>` over lent bytes that a function reads through and hands back moved on, as webpki does.
#[derive(Debug)]
pub struct Reader<'a> { input: &'a [u8], at: usize }

impl<'a> Reader<'a> {
    pub fn new(input: &'a [u8]) -> Self { Reader { input, at: 0 } }
    pub fn at_end(&self) -> bool { self.at == self.input.len() }
    pub fn read_byte(&mut self) -> Result<u8, String> { let b = *self.input.get(self.at).ok_or("end")?; self.at += 1; Ok(b) }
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
    let bytes = [1, 2, 9];
    let mut r = Reader::new(&bytes);
    out += &format!("{:?} {} {:?} ", basic(Some(&mut r), 3), r.at, basic(None, 1));
    format!("{out}{:?}", basic(Some(&mut r), 3))
}

fn main() { println!("{}", run()); }
