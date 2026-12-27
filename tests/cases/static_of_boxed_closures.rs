// A static that holds a lent closure behind `dyn Fn`, next to one that holds a function, as rustls' DhKem.
pub struct Kem<const N: usize> {
    id: u16,
    generator: &'static (dyn Fn() -> Result<(Vec<u8>, u32), String> + Send + Sync),
}

fn curve(n: u8) -> Result<(Vec<u8>, u32), String> {
    if n > 5 { Err(format!("no curve {n}")) } else { Ok((vec![n; 2], n as u32 * 100)) }
}

fn plain() -> Result<(Vec<u8>, u32), String> { Ok((vec![9], 9)) }

static P256: &Kem<32> = &Kem { id: 16, generator: &|| curve(2) };
static P384: &Kem<48> = &Kem { id: 17, generator: &|| curve(7) };
static X: &Kem<32> = &Kem { id: 32, generator: &plain };

pub struct Suite<const N: usize> { kem: &'static Kem<N>, name: &'static str }

pub static SUITE: &Suite<32> = &Suite { kem: P256, name: "a" };
pub static OTHER: &Suite<48> = &Suite { kem: P384, name: "b" };
pub static LAST: &Suite<32> = &Suite { kem: X, name: "c" };

impl<const N: usize> Suite<N> {
    fn make(&self) -> Result<(Vec<u8>, u32), String> { (self.kem.generator)() }
}

pub fn run() -> String {
    format!("{} {} {:?} {} {:?} {} {:?}", SUITE.name, SUITE.kem.id, SUITE.make(), OTHER.name, OTHER.make(), LAST.name, LAST.make())
}
