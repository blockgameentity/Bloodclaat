//! A `match` guard that calls a closure it was given, which may do anything: the lexer of protobuf-support.
#[derive(Clone)]
struct Lexer<'a> { input: &'a str, pos: usize }
impl<'a> Lexer<'a> {
    fn next_char_opt(&mut self) -> Option<char> {
        let c = self.input[self.pos..].chars().next()?;
        self.pos += c.len_utf8();
        Some(c)
    }
    fn next_char_if<P>(&mut self, p: P) -> Option<char>
    where
        P: FnOnce(char) -> bool,
    {
        let mut clone = self.clone();
        match clone.next_char_opt() {
            Some(c) if p(c) => {
                *self = clone;
                Some(c)
            }
            _ => None,
        }
    }
}
fn main() {
    let mut l = Lexer { input: "ab1", pos: 0 };
    let mut asked = 0;
    while l.next_char_if(|c| { asked += 1; c.is_alphabetic() }).is_some() {}
    println!("{} {asked}", l.pos);
    println!("{:?} {:?} {:?}", l.next_char_if(|c| c == 'x'), l.next_char_if(|c| c == '1'), l.next_char_if(|_| true));
}
