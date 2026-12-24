//@ gap: Bytes.default, which is not translated
#[derive(Default)]
struct Parser<C> {
    params: [u16; 4],
    held: C,
}

#[derive(Default)]
struct Bytes {
    parser: Parser<u8>,
    seen: u32,
}

fn main() {
    let bytes = Bytes::default();
    println!("{} {} {}", bytes.seen, bytes.parser.params.len(), bytes.parser.held);
}
