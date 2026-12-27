// A slice pattern on what `?` takes out of a call, as webpki's from_der for u8.
pub struct Input<'a> {
    value: &'a [u8],
}

impl<'a> Input<'a> {
    pub fn as_slice(&self) -> &'a [u8] {
        self.value
    }
}

fn whole(input: &[u8]) -> Result<Input<'_>, u8> {
    if input.first() == Some(&0) { Err(9) } else { Ok(Input { value: input }) }
}

pub fn byte(input: &[u8]) -> Result<u8, u8> {
    match *whole(input)?.as_slice() {
        [b] => Ok(b),
        _ => Err(1),
    }
}

pub fn ends(input: &[u8]) -> Result<(u8, u8), u8> {
    match whole(input)?.as_slice() {
        [a, .., b] => Ok((*a, *b)),
        [a] => Ok((*a, *a)),
        [] => Err(2),
    }
}

pub fn run() -> String {
    format!("{:?} {:?} {:?} {:?} {:?} {:?}", byte(&[5]), byte(&[0]), byte(&[5, 6]), ends(&[3, 4, 5]), ends(&[8]), ends(&[]))
}
