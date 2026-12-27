//@ gap: a slice kept in a struct, replaced while the old one is held
// `mem::take` of a `&[u8]` that a struct keeps, as rustls' DissectHandshakeIter takes its payload: Blood takes what comes
// out for a view of the struct that is then changed.
pub struct Rest<'a> {
    payload: &'a [u8],
}

impl<'a> Rest<'a> {
    fn part(&mut self) -> Option<&'a [u8]> {
        if self.payload.is_empty() {
            return None;
        }
        let left = std::mem::take(&mut self.payload);
        Some(left)
    }
}

pub fn run() -> String {
    let mut r = Rest { payload: &[1, 2] };
    format!("{:?} {:?}", r.part(), r.part())
}
