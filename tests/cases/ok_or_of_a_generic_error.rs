//! `ok_or(DecodeError::Invalid)` where the error is generic and this variant says nothing of its type, as in fax.
#[derive(Debug)]
#[allow(dead_code)]
enum DecodeError<E> {
    Reader(E),
    Invalid,
    Unread,
}

struct Rows<R> {
    reader: R,
    seen: Vec<u16>,
}

impl<E, R: Iterator<Item = Result<u8, E>>> Rows<R> {
    fn advance(&mut self) -> Result<usize, DecodeError<E>> {
        self.seen.clear();
        let mut at: u16 = 65000;
        loop {
            match self.reader.next() {
                Some(Ok(0)) => break,
                Some(Ok(n)) => {
                    at = at.checked_add(n as u16 * 4).ok_or(DecodeError::Invalid)?;
                    self.seen.push(at);
                }
                Some(Err(_)) => return Err(DecodeError::Unread),
                None => {
                    self.seen.last().copied().ok_or(DecodeError::Invalid)?;
                    break;
                }
            }
        }
        Ok(self.seen.len())
    }
}

fn rows(of: Vec<Result<u8, &'static str>>) {
    let mut rows = Rows { reader: of.into_iter(), seen: vec![] };
    for _ in 0..2 {
        println!("{:?} {:?}", rows.advance(), rows.seen);
    }
}

fn main() {
    rows(vec![Ok(3), Ok(9), Ok(0), Ok(2)]);
    rows(vec![Ok(200), Err("broken")]);
    rows(vec![Ok(1), Err("broken"), Ok(1), Ok(0)]);
}
