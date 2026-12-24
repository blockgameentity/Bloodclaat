// Two bounds of one trait on a parameter, which only a copy for the type can have.
struct Both {
    n: u32,
}

trait Holds<T> {
    fn held(&self, t: T) -> u32;
}

impl Holds<u8> for Both {
    fn held(&self, t: u8) -> u32 {
        self.n + u32::from(t)
    }
}

impl Holds<u16> for Both {
    fn held(&self, t: u16) -> u32 {
        self.n * u32::from(t)
    }
}

fn both<S: Holds<u8> + Holds<u16>>(s: S) -> u32 {
    s.held(2u8) + s.held(3u16)
}

struct Wrap<S> {
    s: S,
}

impl<S> Wrap<S>
where
    S: Holds<u8>,
    S: Holds<u16>,
{
    fn twice(&self) -> u32 {
        self.s.held(1u8) + self.s.held(1u16)
    }
}

fn main() {
    println!("{}", both(Both { n: 5 }));
    println!("{}", Wrap { s: Both { n: 7 } }.twice());
}
