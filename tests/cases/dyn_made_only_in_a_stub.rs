//@ gap-beside: derived Default of a generic struct that has to be written out
//@ gap-beside: Bytes.default, which is not translated
//! A generic decoder with drop work that is made a `dyn` only in a function that is a stub: the enum of the `dyn` has
//! no variant for it, so what ends the enum has no arm for it either.
use std::env;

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

trait Decoder {
    fn size(&self) -> u32;
}

struct Named(&'static str);

impl Drop for Named {
    fn drop(&mut self) {
        println!("end of {}", self.0);
    }
}

struct Gif<R> {
    reader: R,
    name: Named,
}

impl<R: AsRef<[u8]>> Decoder for Gif<R> {
    fn size(&self) -> u32 {
        self.reader.as_ref().len() as u32 + self.name.0.len() as u32
    }
}

fn make(name: &'static str) -> Option<Box<dyn Decoder>> {
    let bytes = Bytes::default();
    if bytes.seen + bytes.parser.params.len() as u32 + bytes.parser.held as u32 == 0 {
        return None;
    }
    Some(Box::new(Gif { reader: vec![1u8, 2], name: Named(name) }))
}

fn size(name: &'static str) -> u32 {
    if env::args().count() < 50 {
        return 0;
    }
    match make(name) {
        Some(decoder) => decoder.size(),
        None => 1,
    }
}

fn main() {
    let _kept = Named("main");
    println!("{}", size("gif"));
}
