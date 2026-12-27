// A holder of a lent text that derives Debug, writes the rest when it is dropped, and is ended by value: what it
// writes to is in a cell, and is shown as the text in it.
#[derive(Debug, Clone)]
pub struct Encoding(Vec<u8>);
#[derive(Debug)]
pub struct Encoder<'a> { encoding: &'a Encoding, output: &'a mut String, buffer: [u8; 6], length: u8 }
impl<'a> Drop for Encoder<'a> { fn drop(&mut self) { self.flush() } }
impl Encoding {
    pub fn new_encoder<'a>(&'a self, output: &'a mut String) -> Encoder<'a> { Encoder::new(self, output) }
}
impl<'a> Encoder<'a> {
    pub fn new(encoding: &'a Encoding, output: &'a mut String) -> Self { Encoder { encoding, output, buffer: [0; 6], length: 0 } }
    pub fn append(&mut self, input: &[u8]) {
        for b in input {
            if self.length == 6 { self.flush(); }
            self.buffer[self.length as usize] = *b;
            self.length += 1;
        }
    }
    pub fn finalize(mut self) { self.flush(); }
    fn flush(&mut self) {
        for b in &self.buffer[..self.length as usize] { self.output.push(self.encoding.0[(*b & 15) as usize] as char); }
        self.length = 0;
    }
}
fn main() {
    let e = Encoding(b"0123456789abcdef".to_vec());
    let mut out = String::from("<\"");
    {
        let mut w = Encoder::new(&e, &mut out);
        w.append(b"hello wor");
        println!("{:?}", w);
        println!("{:#?}", w);
    }
    println!("{out}");
    let mut w = e.new_encoder(&mut out);
    w.append(b"abc");
    let shown = format!("{w:?}");
    w.finalize();
    println!("{shown} {out}");
}
