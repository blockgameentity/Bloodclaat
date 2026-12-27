// A decoder over a document it holds by `&mut`, dropped by name before its block ends, on every path or on some, and made by a
// call whose error is given another type, as aws-smithy-xml reads a list and a map.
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
struct Reader { depth: usize, seen: Vec<String> }
impl Reader {
    fn take(&mut self, name: &str) -> Result<(), String> {
        if name == "bad" { return Err(format!("bad after {:?}", self.seen)); }
        self.seen.push(name.to_string());
        Ok(())
    }
    fn list(&mut self, text: &str) -> Result<(), String> {
        self.depth += 1;
        let result = (|| -> Result<(), String> {
            let mut doc = Document::new(text);
            let mut root = doc.root_element().map_err(|e| format!("list: {}", e.0))?;
            while let Some(child) = root.next_tag() {
                let name = child.start_el().name;
                drop(child);
                println!("item {name}");
                self.take(name)?;
            }
            Ok(())
        })();
        self.depth -= 1;
        result
    }
    fn parts(&mut self, input: &str, whole: bool) -> Result<(), String> {
        let mut doc = Document::new(input);
        let mut root = doc.root_element().map_err(|e| format!("parts: {}", e.0))?;
        if whole {
            let local = root.start_el().name.to_owned();
            drop(root);
            let _ = doc;
            return self.take(&local);
        }
        while let Some(mut child) = root.next_tag() {
            let local = child.start_el().name.to_owned();
            if local == "skip" { continue; }
            if local.len() == 1 {
                drop(child);
                println!("part {local}");
                if local == "q" { return Err("quit".to_string()); }
                self.take(&local)?;
            } else if local == "bad" {
                drop(child);
                self.take(&local)?;
            } else {
                println!("text {:?}", text(&mut child));
            }
        }
        println!("root {}", root.start_el().name);
        Ok(())
    }
    fn map(&mut self, input: &str) -> Result<(), String> {
        self.depth += 1;
        let result = (|| -> Result<(), String> {
            let mut doc = Document::new(input);
            let mut root = doc.root_element().map_err(|e| format!("map: {}", e.0))?;
            while let Some(mut entry) = root.next_tag() {
                let mut key: Option<String> = None;
                let mut value: Option<String> = None;
                while let Some(mut field) = entry.next_tag() {
                    let local = field.start_el().name.to_owned();
                    if local == "key" {
                        key = Some(text(&mut field));
                    } else if local == "value" {
                        if input.len() % 2 == 0 {
                            drop(field);
                            value = Some("whole".to_string());
                            println!("after {local}");
                        } else {
                            value = Some(text(&mut field));
                        }
                    }
                }
                drop(entry);
                println!("entry {key:?} {value:?}");
                if let Some(k) = key { self.take(&k)?; }
            }
            Ok(())
        })();
        self.depth -= 1;
        result
    }
}
fn main() {
    let mut r = Reader { depth: 0, seen: Vec::new() };
    for t in ["<l > <a > one / <b > <c > x / / <d > two / /", "<l > <a > / <bad > y / <z > / /", ""] { println!("{:?}", r.list(t)); }
    for t in ["<m > <e > <key > k / <value > v <deep > w / / / <e > <other > q / <key > j / / /", "<m > <e > <key > k / <value > v <deep > w / / / <e > <key > bad / /  /", "<m > <e > <key > bad / <value > v / / <e > / /", ""] { println!("{:?}", r.map(t)); }
    for t in ["<s > <a > one <deep > / / <long > two / <skip > x / <b > / /", "<s > <a > <q > / / <q > z / <b > / /", "<s > <long > w / <bad > y / <b > / /"] { println!("{:?} {:?}", r.parts(t, false), r.parts(t, true)); }
    println!("{} {:?}", r.depth, r.seen);
}
