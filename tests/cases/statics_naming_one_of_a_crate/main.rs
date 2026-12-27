// Several statics that name the same constant of another crate, which only a function can make: each is one.
use hashes::Params;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Id(&'static [u8]);

impl Id {
    const fn from_slice(bytes: &'static [u8]) -> Id { Id(bytes) }
}

const PLAIN: Id = Id::from_slice(b"\x01\x02");

trait Algorithm: Sync {
    fn id(&self) -> Id;
    fn run(&self, m: &[u8]) -> bool;
}

struct Whole {
    sign: Id,
    by: &'static Params,
}

impl Algorithm for Whole {
    fn id(&self) -> Id { self.sign }
    fn run(&self, m: &[u8]) -> bool { self.by.check(m) }
}

static NAMED: &dyn Algorithm = &Whole { sign: PLAIN, by: &hashes::LONG };
static ABSENT: &dyn Algorithm = &Whole { sign: Id::from_slice(b"\x06\t*"), by: &hashes::LONG };
static THIRD: &dyn Algorithm = &Whole { sign: Id::from_slice(b"\x07"), by: &hashes::LONG };

fn main() {
    for a in [NAMED, ABSENT, THIRD] {
        println!("{:?} {} {} {}", a.id(), a.run(b"ab"), a.run(b"bb"), a.run(b"a"));
    }
}
