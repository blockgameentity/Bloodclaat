// Constants that lend a `dyn` of the program, listed and handed out, as webpki's algorithms are.
use std::fmt::Debug;

trait Algorithm: Debug + Sync {
    fn name(&self) -> &str;
    fn verify(&self, n: u32) -> Result<(), u32>;
}

#[derive(Debug)]
struct Ring {
    name: &'static str,
    least: u32,
}

impl Algorithm for Ring {
    fn name(&self) -> &str {
        self.name
    }
    fn verify(&self, n: u32) -> Result<(), u32> {
        if n < self.least { Err(self.least) } else { Ok(()) }
    }
}

pub const SMALL: &dyn Algorithm = &Ring { name: "small", least: 256 };
pub static LARGE: &dyn Algorithm = &Ring { name: "large", least: 2048 };

struct Supported {
    all: &'static [&'static dyn Algorithm],
}

static SUPPORTED: Supported = Supported { all: &[SMALL, LARGE] };

fn chosen(n: u32) -> &'static dyn Algorithm {
    if n < 1000 { SMALL } else { LARGE }
}

fn main() {
    for n in [1, 300, 2000, 4000] {
        let a = chosen(n);
        println!("{} {:?}", a.name(), a.verify(n));
    }
    for a in SUPPORTED.all {
        println!("{a:?} {:?}", a.verify(255));
    }
    println!("{}", LARGE.name());
}
