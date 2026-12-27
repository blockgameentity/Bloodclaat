// A derived `Debug` over a list of what derives it, which holds a type whose own asks libm: jsonwebtoken's PemEncodedKey
// over simple_asn1's blocks over num-bigint.
use std::fmt;

pub struct Big(f64);

impl fmt::Debug for Big {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.3}", self.0.ln())
    }
}

#[derive(Debug)]
pub enum Block {
    Number(usize, Big),
    Sequence(Vec<Block>),
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Private,
}

#[derive(Debug)]
struct Key {
    content: Vec<u8>,
    blocks: Vec<Block>,
    kind: Kind,
}

#[derive(Debug)]
struct Kept {
    key: Key,
    first: Option<Block>,
}

pub fn run() -> String {
    let key = Key { content: vec![1, 2], blocks: vec![Block::Number(1, Big(2.0)), Block::Sequence(vec![Block::Number(3, Big(10.0))])], kind: Kind::Private };
    let one = format!("{:?}", key);
    format!("{} {:?}", one, Kept { key, first: Some(Block::Number(0, Big(1.0))) })
}
