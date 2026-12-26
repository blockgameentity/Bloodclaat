// A slice of an array inside an enum, answered from the arm that binds it.
struct Short {
    buf: [u8; 4],
    used: usize,
}

impl Short {
    fn get(&self) -> &[u8] {
        &self.buf[..self.used]
    }
}

enum Seed {
    Own(Short),
    Fixed([u8; 3]),
    List(Vec<u8>),
}

impl AsRef<[u8]> for Seed {
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::Own(s) => s.get(),
            Self::Fixed(x) => x,
            Self::List(l) => l,
        }
    }
}

enum Certs<'a> {
    Owned { certs: [u16; 3], used: usize },
    Borrowed(&'a [u16]),
}

impl Certs<'_> {
    fn all(&self) -> &[u16] {
        match self {
            Certs::Owned { certs, used } => &certs[..*used],
            Certs::Borrowed(certs) => certs,
        }
    }
}

struct Holder {
    seed: Seed,
}

impl Holder {
    fn short(&self) -> Option<&[u8]> {
        match &self.seed {
            Seed::Own(s) => Some(s.get()),
            _ => None,
        }
    }
}

fn main() {
    let own = Seed::Own(Short { buf: [1, 2, 3, 4], used: 2 });
    println!("{:?} {:?} {:?}", own.as_ref(), Seed::Fixed([7, 8, 9]).as_ref(), Seed::List(vec![5; 5]).as_ref());
    let listed = [4u16, 5, 6, 7];
    println!("{:?} {:?}", Certs::Owned { certs: [1, 2, 3], used: 2 }.all(), Certs::Borrowed(&listed).all());
    println!("{:?} {:?}", Holder { seed: own }.short(), Holder { seed: Seed::Fixed([0; 3]) }.short());
}
