use memchr::memchr::{memchr, memchr2, memchr3, memchr_iter, memrchr};

// Which line and column a place is, as serde_json counts them.
fn position(text: &[u8], i: usize) -> (usize, usize) {
    let start = match memrchr(b'\n', &text[..i]) {
        Some(at) => at + 1,
        None => 0,
    };
    (1 + memchr_iter(b'\n', &text[..start]).count(), i - start)
}

fn main() {
    let text: Vec<u8> = b"one\ntwo\n\"three\\\"\nfour".to_vec();
    println!("{:?} {:?}", memchr(b'o', &text), memchr(b'z', &text));
    println!("{:?} {:?}", memchr2(b'\\', b'"', &text), memchr3(b'r', b'h', b'\n', &text));
    println!("{:?} {:?}", memrchr(b'o', &text), memrchr(b'z', &text));
    for i in [0, 3, 4, text.len()] {
        println!("{:?}", position(&text, i));
    }
}
