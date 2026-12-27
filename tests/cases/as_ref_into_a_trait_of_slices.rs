// An array lent as a slice to a function of a trait that `[T]` and `u8` have, as rustls' check of the accepted hello.
pub struct Choice(u8);
impl From<Choice> for bool { fn from(c: Choice) -> bool { c.0 == 1 } }
pub trait SameAs { fn same(&self, other: &Self) -> Choice; }
impl SameAs for u8 { fn same(&self, other: &u8) -> Choice { Choice((self == other) as u8) } }
impl<T: SameAs> SameAs for [T] {
    fn same(&self, other: &[T]) -> Choice {
        if self.len() != other.len() { return Choice(0); }
        let mut x = 1u8;
        for (a, b) in self.iter().zip(other.iter()) { x &= a.same(b).0; }
        Choice(x)
    }
}

pub struct Expander(Vec<u8>);
fn expand_label(e: &Expander) -> [u8; 8] { let mut out = [0u8; 8]; for (i, b) in e.0.iter().take(8).enumerate() { out[i] = *b; } out }

pub struct Random([u8; 32]);

fn confirm(e: &Expander, hello: &Random, short: &[u8]) -> (Result<u8, String>, Result<u8, String>) {
    let derived: [u8; 8] = expand_label(e);
    let a = match SameAs::same(derived.as_ref(), hello.0[24..].as_ref()).into() { true => Ok(1), false => Err("no".to_string()) };
    let b = match SameAs::same(derived.as_ref(), short).into() { true => Ok(2), false => Err("short".to_string()) };
    (a, b)
}

pub fn run() -> String {
    let mut r = Random([0; 32]);
    for i in 0..8 { r.0[24 + i] = i as u8 + 1; }
    let e = Expander(vec![1, 2, 3, 4, 5, 6, 7, 8]);
    format!("{:?} {:?}", confirm(&e, &r, &[1, 2, 3, 4, 5, 6, 7, 8]), confirm(&Expander(vec![9]), &r, &[1]))
}
