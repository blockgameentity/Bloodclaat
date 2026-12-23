//! `char::encode_utf8` into a temporary buffer, whose result is the character's text.
fn show(s: &str) {
    println!("{s} {}", s.len());
}

fn pass(c: char) {
    show(c.encode_utf8(&mut [0u8; 4]));
}

fn main() {
    pass('a');
    pass('é');
    pass('€');
    show('x'.encode_utf8(&mut [0; 8]));
}
