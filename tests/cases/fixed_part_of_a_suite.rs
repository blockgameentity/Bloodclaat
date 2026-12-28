// A `&'static dyn` read out of what a method lends, as rustls' `SupportedCipherSuite::hash_provider`, and an anchor
// that a chain is made with, lent by the list and not by the function, as webpki's `build_chain`.
use std::fmt::Debug;

trait Hash: Send + Sync { fn size(&self) -> usize; fn start(&self, seed: u8) -> Vec<u8>; }
struct Short; struct Long { size: usize }
impl Hash for Short { fn size(&self) -> usize { 2 } fn start(&self, seed: u8) -> Vec<u8> { vec![seed; 2] } }
impl Hash for Long { fn size(&self) -> usize { self.size } fn start(&self, seed: u8) -> Vec<u8> { vec![seed; self.size] } }
static SHORT: Short = Short;
static LONG: Long = Long { size: 4 };

struct Common { name: &'static str, hash: &'static dyn Hash }
struct Old { common: Common, rounds: u32 }
struct New { common: Common }
#[derive(Clone, Copy)]
enum Suite { Old(&'static Old), New(&'static New) }
static OLD: Old = Old { common: Common { name: "old", hash: &SHORT }, rounds: 3 };
static NEW: New = New { common: Common { name: "new", hash: &LONG } };
impl Suite {
    fn hash(&self) -> &'static dyn Hash { self.common().hash }
    fn common(&self) -> &Common { match self { Suite::Old(o) => &o.common, Suite::New(n) => &n.common } }
}

#[derive(Debug)]
struct Anchor<'a> { subject: &'a [u8] }
#[derive(Debug)]
struct Cert<'a> { der: &'a [u8], issuer: &'a [u8] }
struct Partial<'p> { end: &'p Cert<'p>, used: usize }
struct Verified<'p> { end: &'p Cert<'p>, used: usize, anchor: &'p Anchor<'p> }
impl<'p> Verified<'p> { fn new(end: &'p Cert<'p>, anchor: &'p Anchor<'p>, partial: Partial<'p>) -> Self { Self { end, used: partial.used, anchor } } }
struct Options<'a, 'p> { anchors: &'p [Anchor<'p>], limit: &'a u32 }
impl<'a, 'p: 'a> Options<'a, 'p> {
    fn chain(&self, end: &'p Cert<'p>) -> Result<Verified<'p>, String> {
        let mut path = Partial { end, used: 0 };
        match self.inner(&mut path, 0) {
            Ok(anchor) => Ok(Verified::new(end, anchor, path)),
            Err(e) => Err(e),
        }
    }
    fn inner(&self, path: &mut Partial<'p>, depth: u32) -> Result<&'p Anchor<'p>, String> {
        if depth > *self.limit { return Err("too deep".to_string()); }
        for anchor in self.anchors { path.used += 1; if anchor.subject == path.end.issuer { return Ok(anchor); } }
        Err(format!("no anchor for {:?}", path.end.der))
    }
}

fn main() {
    for suite in [Suite::Old(&OLD), Suite::New(&NEW)] {
        let hash = suite.hash();
        println!("{} {} {:?}", suite.common().name, hash.size(), hash.start(5));
        if let Suite::Old(o) = suite { println!("{}", o.rounds); }
    }
    let bytes = vec![1u8, 2, 3];
    let anchors = vec![Anchor { subject: &bytes[..1] }, Anchor { subject: &bytes[1..] }];
    let options = Options { anchors: &anchors, limit: &2 };
    for issuer in [&bytes[1..], &bytes[..2]] {
        let end = Cert { der: &bytes, issuer };
        match options.chain(&end) { Ok(v) => println!("{} {:?} {:?}", v.used, v.anchor, v.end.der), Err(e) => println!("{e}") }
    }
}
