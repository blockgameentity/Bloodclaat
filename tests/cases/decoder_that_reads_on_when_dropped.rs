// A decoder over a document it holds by `&mut`, which makes another over the same one and reads on to its end when dropped,
// as aws-smithy-xml's `ScopedDecoder`: each way out ends them in order, and the document goes on where they stopped.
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
impl<'inp> StartEl<'inp> { fn ends(&self, depth: usize) -> bool { self.depth == depth } }
impl<'inp> Document<'inp> {
    pub fn root_element<'a>(&'a mut self) -> Result<ScopedDecoder<'inp, 'a>, Fault> {
        let start_el = self.next_start_element().ok_or_else(|| Fault("no root element".to_string()))?;
        Ok(ScopedDecoder { doc: self, start_el, terminated: false })
    }
}
pub struct ScopedDecoder<'inp, 'a> { doc: &'a mut Document<'inp>, start_el: StartEl<'inp>, terminated: bool }
impl Drop for ScopedDecoder<'_, '_> { fn drop(&mut self) { let mut n = 0; for _ in &mut *self { n += 1; } println!("end {} {n}", self.start_el.name); } }
impl<'inp> ScopedDecoder<'inp, '_> {
    pub fn start_el<'a>(&'a self) -> &'a StartEl<'inp> { &self.start_el }
    pub fn next_tag<'a>(&'a mut self) -> Option<ScopedDecoder<'inp, 'a>> {
        let next_tag = next_start_element(self)?;
        Some(self.nested_decoder(next_tag))
    }
    fn nested_decoder<'a>(&'a mut self, start_el: StartEl<'inp>) -> ScopedDecoder<'inp, 'a> {
        ScopedDecoder { doc: self.doc, start_el, terminated: false }
    }
}
impl<'inp> Iterator for ScopedDecoder<'inp, '_> {
    type Item = Result<(XmlToken<'inp>, usize), Fault>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.start_el.closed { self.terminated = true; }
        if self.terminated { return None; }
        let (tok, depth) = match self.doc.next() { Some(Ok((tok, depth))) => (tok, depth), other => return other };
        match tok.0 { Token::Close if self.start_el.ends(depth) => { self.terminated = true; return None; } _ => {} }
        Some(Ok((tok, depth)))
    }
}
fn text(d: &mut ScopedDecoder) -> String {
    let mut out = String::new();
    for t in d { if let Ok((XmlToken(Token::Text { text }), _)) = t { out.push_str(text); } }
    out
}
struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("loud {}", self.0); } }
fn find(d: &mut Document, want: &str) -> Result<usize, Fault> {
    let _first = Loud("first");
    let mut root = d.root_element()?;
    let _second = Loud("second");
    while let Some(mut tag) = root.next_tag() {
        let _in = Loud("in");
        if tag.start_el().name == want { return Ok(tag.start_el().depth); }
        while let Some(mut inner) = tag.next_tag() {
            if inner.start_el().name == want { let t = text(&mut inner); println!("{t}"); return Ok(inner.start_el().depth); }
            if inner.start_el().name == "skip" { continue; }
            if inner.start_el().name == "stop" { break; }
        }
    }
    Err(Fault("none".to_string()))
}
fn main() {
    for want in ["b", "e", "g", "zz"] {
        let mut d = Document::new("<a > <b > one / <c > <skip > x / <e > deep / <stop > y / <g > z / / / <h > more / tail");
        println!("{want}: {:?}", find(&mut d, want));
        println!("next: {:?} at {}", d.next_start_element().map(|e| e.name), d.depth);
    }
}
