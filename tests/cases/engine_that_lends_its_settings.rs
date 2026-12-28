// A field that lends a value of a type parameter, asked by a trait's method for what it lends in turn, as base64's encoders ask
// their engine for its configuration; and an iterator over what a generic store lends, as litemap's.
trait Settings { fn padding(&self) -> bool; }
trait Engine { type Config: Settings; fn encode(&self, input: &[u8], output: &mut [u8]) -> usize; fn config(&self) -> &Self::Config; }
struct Plain { pad: bool }
impl Settings for Plain { fn padding(&self) -> bool { self.pad } }
struct Hex { digits: [u8; 16], config: Plain }
impl Engine for Hex {
    type Config = Plain;
    fn encode(&self, input: &[u8], output: &mut [u8]) -> usize {
        for (i, b) in input.iter().enumerate() { output[2 * i] = self.digits[(b >> 4) as usize]; output[2 * i + 1] = self.digits[(b & 15) as usize]; }
        2 * input.len()
    }
    fn config(&self) -> &Plain { &self.config }
}
struct Encoder<'e, E: Engine> { engine: &'e E }
impl<'e, E: Engine> Encoder<'e, E> {
    fn encode(&self, bytes: &[u8], out: &mut String) {
        let mut buf = [0u8; 9];
        for chunk in bytes.chunks(4) {
            let mut len = self.engine.encode(chunk, &mut buf);
            if chunk.len() != 4 && self.engine.config().padding() { buf[len] = b'='; len += 1; }
            out.push_str(std::str::from_utf8(&buf[..len]).unwrap());
        }
    }
}

trait Store<'a, K: 'a> { type Iter: Iterator<Item = &'a K>; fn lm_iter(&'a self) -> Self::Iter; }
impl<'a, K: 'a> Store<'a, K> for Vec<K> { type Iter = std::slice::Iter<'a, K>; fn lm_iter(&'a self) -> Self::Iter { self.iter() } }

fn main() {
    let hex = Hex { digits: *b"0123456789abcdef", config: Plain { pad: true } };
    let mut out = String::new();
    Encoder { engine: &hex }.encode(b"\x00\x1f\xffabc", &mut out);
    println!("{out}");
    let bare = Hex { digits: *b"0123456789ABCDEF", config: Plain { pad: false } };
    Encoder { engine: &bare }.encode(&[171], &mut out);
    println!("{out}");
    println!("{}", vec![3u32, 4].lm_iter().sum::<u32>());
}
