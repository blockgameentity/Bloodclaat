// `f(self)` for an iterator of the program's own, where `f` takes `&mut impl Iterator`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token<'i> { Start { local: &'i str }, Text { text: &'i str }, End { empty: bool }, Close }
#[derive(Debug)]
pub struct XmlToken<'i>(Token<'i>);
#[derive(Debug)]
pub struct Fault(String);
#[derive(Debug, PartialEq)]
pub struct StartEl<'i> { name: &'i str, attrs: Vec<String>, closed: bool, depth: usize }
struct Words<'i> { rest: &'i str }
impl<'i> Iterator for Words<'i> {
    type Item = Result<Token<'i>, String>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() { return None; }
        let (one, rest) = match self.rest.find(' ') { Some(at) => (&self.rest[..at], &self.rest[at + 1..]), None => (self.rest, "") };
        self.rest = rest;
        Some(match one.as_bytes()[0] {
            b'<' => Ok(Token::Start { local: &one[1..] }),
            b'>' => Ok(Token::End { empty: one.len() > 1 }),
            b'/' => Ok(Token::Close),
            b'!' => Err(one.to_string()),
            _ => Ok(Token::Text { text: one }),
        })
    }
}
pub struct Document<'a> { tokenizer: Words<'a>, depth: usize }
impl<'inp> Document<'inp> {
    pub fn new(doc: &'inp str) -> Self { Document { tokenizer: Words { rest: doc }, depth: 0 } }
    pub fn next_start_element<'a>(&'a mut self) -> Option<StartEl<'inp>> { next_start_element(self) }
}
impl<'inp> Iterator for Document<'inp> {
    type Item = Result<(XmlToken<'inp>, usize), Fault>;
    fn next<'a>(&'a mut self) -> Option<Result<(XmlToken<'inp>, usize), Fault>> {
        let tok = self.tokenizer.next()?;
        let tok = match tok { Err(e) => return Some(Err(Fault(e))), Ok(tok) => tok };
        match tok {
            Token::Close | Token::End { empty: true } => self.depth -= 1,
            t @ Token::Start { .. } => { self.depth += 1; return Some(Ok((XmlToken(t), self.depth - 1))); }
            _ => {}
        }
        Some(Ok((XmlToken(tok), self.depth)))
    }
}
fn next_start_element<'a, 'inp>(tokens: &'a mut impl Iterator<Item = Result<(XmlToken<'inp>, usize), Fault>>) -> Option<StartEl<'inp>> {
    let mut out = StartEl { name: "", attrs: Vec::new(), closed: false, depth: 0 };
    loop {
        match tokens.next()? {
            Ok((XmlToken(Token::Start { local }), depth)) => { out.name = local; out.depth = depth; }
            Ok((XmlToken(Token::Text { text }), _)) => out.attrs.push(text.to_string()),
            Ok((XmlToken(Token::End { empty: false }), _)) => break,
            Ok((XmlToken(Token::End { empty: true }), _)) => { out.closed = true; break; }
            _ => {}
        }
    }
    Some(out)
}
fn main() {
    let mut d = Document::new("<a x > <b >/ ! <c y z > t / /");
    while let Some(el) = d.next_start_element() { println!("{el:?}"); }
    println!("{}", d.depth);
}
