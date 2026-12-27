// Two parts read one after the other through a `&mut Reader`, both used after.
struct Reader<'a> { input: &'a [u8], at: usize }
#[derive(Clone, Copy, Debug, PartialEq)]
struct Input<'a> { bytes: &'a [u8] }

impl<'a> Reader<'a> {
    fn new(input: &'a [u8]) -> Self { Reader { input, at: 0 } }
    fn read(&mut self, n: usize) -> Result<Input<'a>, String> {
        let to = self.at + n;
        if to > self.input.len() { return Err(format!("short by {}", to - self.input.len())); }
        let r = &self.input[self.at..to];
        self.at = to;
        Ok(Input { bytes: r })
    }
}

fn part<'a>(r: &mut Reader<'a>) -> Result<Input<'a>, String> {
    let n = r.read(1)?.bytes[0] as usize;
    r.read(n)
}

fn both(r: &mut Reader<'_>) -> Result<usize, String> {
    let first = part(r)?;
    let second = part(r)?;
    Ok(first.bytes.len() * 10 + second.bytes.len() + (first == second) as usize * 100)
}

fn pair<'a>(bytes: &'a [u8]) -> Result<(Input<'a>, Input<'a>), String> {
    let mut r = Reader::new(bytes);
    let first = part(&mut r)?;
    let second = part(&mut r)?;
    Ok((first, second))
}

fn main() {
    let bytes = vec![2, 7, 8, 1, 9, 2, 7, 8];
    let mut r = Reader::new(&bytes);
    println!("{:?} {}", both(&mut r), r.at);
    println!("{:?} {}", both(&mut r), r.at);
    println!("{:?}", pair(&bytes));
    println!("{:?}", pair(&bytes[5..]));
}
