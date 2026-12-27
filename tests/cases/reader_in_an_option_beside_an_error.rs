// An `Option<&mut Reader>` over lent bytes in a function whose error names no lifetime but keeps bytes that are there for
// good, a reader's own input type among them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Input<'a> { value: &'a [u8] }

#[derive(Debug)]
struct Reader<'a> { input: Input<'a>, at: usize }

impl<'a> Reader<'a> {
    fn new(input: Input<'a>) -> Self { Reader { input, at: 0 } }
    fn at_end(&self) -> bool { self.at == self.input.value.len() }
    fn read_byte(&mut self) -> Result<u8, Error> {
        let b = *self.input.value.get(self.at).ok_or(Error::BadDer)?;
        self.at += 1;
        Ok(b)
    }
}

#[derive(Debug, PartialEq)]
struct Required { id: Input<'static>, present: Vec<u8> }

#[derive(Debug, PartialEq)]
enum Error { BadDer, NotFound(Required) }

fn basic(input: Option<&mut Reader<'_>>, count: u8) -> Result<(), Error> {
    let (ca, most) = match input {
        Some(input) => {
            let ca = input.read_byte()? == 1;
            let most = if !input.at_end() { Some(input.read_byte()?) } else { None };
            (ca, most)
        }
        None => (false, None),
    };
    match (ca, most) {
        (true, Some(n)) if count > n => Err(Error::NotFound(Required { id: Input { value: &[4, 2] }, present: vec![n] })),
        _ => Ok(()),
    }
}

fn names(constraints: Option<&mut Reader<'_>>) -> Result<u8, Error> {
    let constraints = match constraints {
        Some(input) => input,
        None => return Ok(0),
    };
    let first = constraints.read_byte()?;
    Ok(first + constraints.read_byte()?)
}

fn main() {
    let bytes = [1, 2, 9, 7];
    let mut r = Reader::new(Input { value: &bytes });
    println!("{:?} {}", basic(Some(&mut r), 3), r.at);
    println!("{:?} {:?} {}", names(Some(&mut r)), names(None), r.at);
    println!("{:?} {:?} {}", basic(Some(&mut r), 3), basic(None, 1), r.at_end());
}
