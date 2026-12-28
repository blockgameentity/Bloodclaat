//@ gap: a parser of lent text that a closure which leaves early hands to another closure
// The reader of what stands behind a separator in rustls-pki-types: its closure hands the parser on to the one it was given.
// Blood lends no local parser to a function that leads there, in any spelling.
struct Parser<'a> { state: &'a [u8] }
impl<'a> Parser<'a> {
    fn read_atomically<T, F>(&mut self, inner: F) -> Option<T> where F: FnOnce(&mut Parser<'_>) -> Option<T> {
        let state = self.state;
        let result = inner(self);
        if result.is_none() { self.state = state; }
        result
    }
    fn read_byte(&mut self) -> Option<u8> {
        let (&b, tail) = self.state.split_first()?;
        self.state = tail;
        Some(b)
    }
    fn read_separator<T, F>(&mut self, sep: u8, index: usize, inner: F) -> Option<T> where F: FnOnce(&mut Parser<'_>) -> Option<T> {
        self.read_atomically(move |p| {
            if index > 0 { if p.read_byte()? != sep { return None; } }
            inner(p)
        })
    }
    fn read_pair(&mut self) -> Option<(u8, u8)> {
        let first = self.read_separator(b':', 0, |p| p.read_byte())?;
        let second = self.read_separator(b':', 1, |p| p.read_byte())?;
        Some((first, second))
    }
}

fn main() {
    for text in ["a:b", "a", "ab"] {
        let mut parser = Parser { state: text.as_bytes() };
        println!("{text}: {:?}, left {:?}", parser.read_pair(), parser.state);
    }
}
