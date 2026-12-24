#[derive(Clone, Copy)]
struct Short<const N: usize> {
    bytes: [u8; N],
}

struct Code(Short<3>);

fn main() {
    let code;
    if std::env::args().count() > 5 {
        code = Code(Short { bytes: *b"abc" });
    } else {
        code = Code(Short { bytes: *b"und" });
    }
    println!("{}", std::str::from_utf8(&code.0.bytes).unwrap());
}
