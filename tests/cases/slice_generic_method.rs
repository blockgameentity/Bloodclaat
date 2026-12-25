//@ gap: implementation of Find for a reference
trait Find {
    fn first(&self) -> Option<u8>;
    fn at<P: Fn(u8) -> bool>(&self, p: P) -> Option<usize>;
}

impl<'a> Find for &'a [u8] {
    fn first(&self) -> Option<u8> {
        self.iter().next().copied()
    }
    fn at<P: Fn(u8) -> bool>(&self, p: P) -> Option<usize> {
        self.iter().position(|&b| p(b))
    }
}

fn comma(text: &[u8]) -> usize {
    text.at(|c| c == b',').unwrap_or(text.len())
}

fn main() {
    println!("{}", comma(b"ab,cd"));
    println!("{}", comma(b"abcd"));
}
