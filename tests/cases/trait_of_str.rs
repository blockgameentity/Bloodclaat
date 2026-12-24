// A trait implemented for `&str`, as a parser's input is, reached both by calls that know the type
// and by a generic function that does not.

trait Stream {
    type Token;
    fn next_token(&mut self) -> Option<Self::Token>;
    fn left(&self) -> usize;
    fn rest(&self) -> Self;
}

impl<'i> Stream for &'i str {
    type Token = char;

    fn next_token(&mut self) -> Option<char> {
        let c = self.chars().next()?;
        *self = &self[c.len_utf8()..];
        Some(c)
    }

    fn left(&self) -> usize {
        self.len()
    }

    fn rest(&self) -> Self {
        self
    }
}

fn count<I: Stream>(input: &mut I) -> usize {
    let mut n = 0;
    while input.next_token().is_some() {
        n += 1;
    }
    n
}

fn first<I: Stream<Token = char>>(input: &mut I) -> (Option<char>, usize) {
    let c = input.next_token();
    (c, input.rest().left())
}

fn main() {
    let mut text = "héllo";
    println!("{:?}", text.next_token());
    println!("{} {}", text.left(), text.rest());
    println!("{:?}", first(&mut text));
    println!("{}", count(&mut text));
    println!("{:?} {}", text.next_token(), text.len());
}
