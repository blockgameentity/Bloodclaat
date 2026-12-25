// A `char` tried as a byte, and a byte as a `char`, as regex-syntax does between its classes of
// bytes and of code points.
fn byte(c: char) -> Option<u8> {
    u8::try_from(c).ok()
}

fn main() {
    for c in ['a', '\u{ff}', '\u{100}', 'é'] {
        println!("{:?}", byte(c));
        match u8::try_from(c) {
            Ok(b) => println!("{b} {:?}", char::try_from(b)),
            Err(e) => println!("{e} {e:?}"),
        }
    }
    let wide: char = char::try_from(200u8).unwrap();
    println!("{wide} {}", u8::try_from(wide).expect("a byte"));
}
