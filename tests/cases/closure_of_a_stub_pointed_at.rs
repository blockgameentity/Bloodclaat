//@ gap-beside: derived Default of a generic struct that has to be written out
//@ gap-beside: Bytes.default, which is not translated
//! A closure pointed at by its number in a function that is a stub: what calls through the number names it no longer.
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

fn told(n: u32, step: fn(u32) -> u32) -> u32 {
    step(step(n))
}

pub fn left_out(n: u32) -> u32 {
    let bytes = Bytes::default();
    let more = bytes.seen + bytes.parser.params.len() as u32 + bytes.parser.held as u32;
    told(n + more, |v| {
        println!("left out {v}");
        v + 100
    })
}

fn kept(n: u32) -> u32 {
    told(n, |v| {
        println!("doubled {v}");
        v * 2
    }) + told(n, |v| {
        println!("tripled {v}");
        v * 3
    })
}

fn main() {
    println!("{}", kept(5));
}
