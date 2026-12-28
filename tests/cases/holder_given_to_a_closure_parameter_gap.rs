//@ gap: Input.read_all: a local that lends a list, given `mut` to a closure that is a parameter
//@ gap: Reader.pair: what a second closure makes of a parameter that lends a list
// A reader that lends its input, given to closures that are parameters, as untrusted's `read_all` and ipnet's `read_seq_3`.
struct Input<'a>(&'a [u8]);
struct Reader<'a> {
    of: &'a [u8],
    at: usize,
}
impl<'a> Input<'a> {
    fn read_all<F, R, E>(&self, left: E, read: F) -> Result<R, E>
    where
        F: FnOnce(&mut Reader<'a>) -> Result<R, E>,
    {
        let mut input = Reader { of: self.0, at: 0 };
        let r = read(&mut input)?;
        if input.at == input.of.len() {
            Ok(r)
        } else {
            Err(left)
        }
    }
}
impl<'a> Reader<'a> {
    fn byte(&mut self) -> Option<u8> {
        let b = *self.of.get(self.at)?;
        self.at += 1;
        Some(b)
    }
    fn pair<A, B, PA, PB>(&mut self, pa: PA, pb: PB) -> Option<(A, B)>
    where
        PA: FnOnce(&mut Reader<'a>) -> Option<A>,
        PB: FnOnce(&mut Reader<'a>) -> Option<B>,
    {
        let a = pa(self);
        let b = if a.is_some() { pb(self) } else { None };
        match (a, b) {
            (Some(a), Some(b)) => Some((a, b)),
            _ => None,
        }
    }
}
fn main() {
    let r: Result<u8, u8> = Input(b"a").read_all(1, |r| r.byte().ok_or(2));
    println!("{r:?}");
    println!(
        "{:?}",
        Reader { of: b"xy", at: 0 }.pair(|r| r.byte(), |r| r.byte().map(u32::from))
    );
}
