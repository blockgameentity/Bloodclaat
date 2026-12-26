// `Bytes` shares one block: clones and parts copy nothing and each ends on its own.
// Buf, which the translator does not finish, leaves gaps in the crate itself.
//@ gaps-in: bytes
use bytes::{Buf, BufMut, Bytes, BytesMut};

struct Frame {
    head: Bytes,
    body: Bytes,
}

fn cut(mut all: Bytes) -> Frame {
    let head = all.split_to(2);
    Frame { head, body: all }
}

fn main() {
    piece();
    let text = Bytes::copy_from_slice(b"hello, world");
    let mut rest = text.clone();
    let first = rest.split_to(5);
    let tail = rest.split_off(2);
    println!("{} {} {}", first.len(), rest.len(), tail.len());
    println!("{:?} {:?} {:?}", first, rest, tail);
    let middle = text.slice(3..8);
    let end = text.slice(7..);
    println!("{:?} {:?} {}", middle, end, middle[0]);
    let mut cut_short = end.clone();
    cut_short.truncate(2);
    println!("{:?} {}", cut_short, cut_short.is_empty());
    cut_short.clear();
    println!("{:?} {}", cut_short, cut_short.is_empty());
    let frame = cut(Bytes::from(vec![7u8, 8, 9, 10]));
    println!("{:?} {:?}", &frame.head[..], &frame.body[..]);
    let seven = Bytes::from_static(b"\x07\x08");
    println!("{} {}", frame.head == seven, frame.body == frame.head);
    println!("{}", many());
    written();
    println!("{}", streamed());
    buffered();
    filled();
    let none = Bytes::new();
    let sum: u32 = frame.body.iter().map(|&b| b as u32).sum();
    println!("{} {sum} {:?}", none.len(), Bytes::from(String::from("a\"b\\\n\x01")));
    let mut all = Vec::new();
    all.push(text.clone());
    all.push(middle);
    for part in &all {
        println!("{}", part.len());
    }
}
// A hundred thousand clones and parts of 64 MiB: were one of them a copy, the case would not end.
fn many() -> u64 {
    let big = Bytes::from(vec![1u8; 64 << 20]);
    let mut sum = 0;
    for i in 0..100_000usize {
        let whole = big.clone();
        let mut part = big.slice(i..i + 10);
        let head = part.split_to(4);
        sum += (whole.len() + head.len() + part.len()) as u64;
    }
    sum
}

// A `BytesMut` is its own: what is cut off is written without the rest changing.
fn written() {
    let mut buf = BytesMut::with_capacity(32);
    buf.extend_from_slice(b"hello world");
    let mut head = buf.split_to(5);
    head[0] = b'j';
    buf[0] = b'_';
    head.extend_from_slice(b"!");
    println!("{:?} {:?}", head, buf);
    let tail = buf.split_off(3);
    buf.resize(5, b'.');
    println!("{:?} {:?} {}", buf, tail, buf.len());
    let mut copy = buf.clone();
    copy[1] = b'W';
    copy.truncate(2);
    println!("{:?} {:?}", buf, copy);
    buf.reserve(100);
    let all = buf.split();
    println!("{} {} {}", buf.is_empty(), all.len(), &all[..] == b"_wo..");
    let frozen: Bytes = all.freeze();
    let shared = frozen.clone();
    println!("{:?} {}", shared, BytesMut::from(&b"ab"[..]).len());
    let mut none = BytesMut::new();
    none.clear();
    println!("{}", none.len());
}

// 64 MiB cut off 16 KiB at a time, from each kind: were what is left copied each time, the case
// would not end.
fn streamed() -> u64 {
    let mut left = BytesMut::new();
    let block = [3u8; 1 << 16];
    for _ in 0..1024 {
        left.extend_from_slice(&block);
    }
    let mut all = left.clone().freeze();
    let mut sum = 0;
    while !left.is_empty() {
        let head = left.split_to(16 << 10);
        let same = all.split_to(16 << 10);
        sum += (head.len() + same.len()) as u64 + head[0] as u64;
    }
    sum
}

// `Buf` on the two, through a bound, and `BufMut::put_slice`.
fn read<B: Buf>(mut from: B) -> u64 {
    let mut sum = from.chunk()[0] as u64;
    from.advance(2);
    sum = sum * 1000 + from.remaining() as u64;
    sum * 1000 + from.chunk()[0] as u64
}

fn buffered() {
    let mut out = BytesMut::new();
    out.put_slice(b"abcdefgh");
    let frozen = out.clone().freeze();
    println!("{} {}", read(frozen.clone()), read(out));
    let mut rest = frozen.clone();
    let part = rest.copy_to_bytes(3);
    println!("{:?} {:?} {}", part, rest, rest.has_remaining());
}

// `BytesMut`'s own ways of putting, directly and through a bound.
fn put<B: BufMut>(into: &mut B) {
    into.put_u8(7);
    into.put_i8(-2);
    into.put_u16(513);
    into.put_bytes(b'-', 3);
}

fn filled() {
    let mut out = BytesMut::new();
    put(&mut out);
    out.put_u8(1);
    let mut more = BytesMut::new();
    more.put(out.clone());
    more.put(&mut out);
    let mut left = Bytes::copy_from_slice(b"tail");
    more.put(&mut left);
    println!("{:?}", left);
    let data = vec![3u8, 4, 5];
    let s: &[u8] = &data;
    more.put(&b"ab"[..]);
    more.put(s);
    println!("{:?} {}", more, out.len());
}

// A type that derives `PartialEq` over the two, which is not compared here.
#[derive(PartialEq, Eq, Debug)]
pub struct Piece {
    pub name: String,
    pub data: Bytes,
    pub rest: Option<BytesMut>,
}

pub fn piece() {
    let piece = Piece { name: "one".to_string(), data: Bytes::from_static(b"abc"), rest: None };
    println!("{} {}", piece.name, piece.data.len());
    let same = Bytes::from_static(b"abc");
    println!("{} {}", piece.data == same, piece.rest.is_none());
}
