// An iterator over an iterator of results that answers what it matched, an error too.
struct LineCol<I> {
    iter: I,
    line: usize,
    col: usize,
}

impl<I: Iterator<Item = Result<u8, String>>> Iterator for LineCol<I> {
    type Item = Result<u8, String>;
    fn next(&mut self) -> Option<Result<u8, String>> {
        match self.iter.next() {
            None => None,
            Some(Ok(b'\n')) => {
                self.line += 1;
                self.col = 0;
                Some(Ok(b'\n'))
            }
            Some(Ok(c)) => {
                self.col += 1;
                Some(Ok(c))
            }
            Some(Err(e)) => Some(Err(e)),
        }
    }
}

fn main() {
    let of = vec![Ok(b'a'), Ok(b'\n'), Ok(b'b'), Ok(b'c'), Err("ended".to_string())];
    let mut it = LineCol { iter: of.into_iter(), line: 1, col: 0 };
    while let Some(x) = it.next() {
        println!("{x:?} at {}:{}", it.line, it.col);
    }
}
