// Methods that hand out what an optional field holds, unless something speaks against it.
#[derive(Clone, Debug)]
struct Engine {
    states: Vec<u32>,
    most: usize,
}

impl Engine {
    fn max_len(&self) -> usize {
        self.most
    }
}

#[derive(Debug)]
struct Wrapped(Option<Engine>);

#[derive(Debug)]
struct Boxed {
    of: Option<Box<Engine>>,
    looks: usize,
}

impl Wrapped {
    fn get(&self, len: usize, earliest: bool) -> Option<&Engine> {
        let engine = self.0.as_ref()?;
        if earliest && len > 128 {
            return None;
        }
        if len >= engine.max_len() {
            return None;
        }
        Some(engine)
    }
    fn first(&self) -> Option<u32> {
        let engine = self.0.as_ref()?;
        engine.states.first().copied()
    }
}

impl Boxed {
    fn get(&self, len: usize) -> Option<&Engine> {
        let engine = self.of.as_ref()?;
        if len + self.looks >= engine.max_len() {
            return None;
        }
        Some(engine)
    }
}

enum Seed {
    Hashed(Hash),
    Random([u8; 4]),
}

struct Hash {
    buf: [u8; 6],
    used: usize,
}

impl AsRef<[u8]> for Hash {
    fn as_ref(&self) -> &[u8] {
        &self.buf[..self.used]
    }
}

impl AsRef<[u8]> for Seed {
    fn as_ref(&self) -> &[u8] {
        match self {
            Seed::Hashed(h) => h.as_ref(),
            Seed::Random(r) => r.as_ref(),
        }
    }
}

enum Certs<'a> {
    Owned { certs: [Option<u16>; 3], used: usize },
    Borrowed(&'a [Option<u16>]),
}

impl Certs<'_> {
    fn all(&self) -> &[Option<u16>] {
        match self {
            Certs::Owned { certs, used } => &certs[..*used],
            Certs::Borrowed(certs) => certs,
        }
    }
}

fn main() {
    let engine = Engine { states: vec![5, 6], most: 200 };
    let w = Wrapped(Some(engine.clone()));
    let b = Boxed { of: Some(Box::new(engine)), looks: 10 };
    for (len, earliest) in [(5, true), (150, true), (150, false), (195, false), (200, false)] {
        println!("{len} {:?} {:?}", w.get(len, earliest).map(|e| e.states.len()), b.get(len).map(|e| e.most));
    }
    println!("{:?} {:?} {:?}", w.first(), Wrapped(None).first(), Wrapped(None).get(1, false).is_some());
    println!("{:?}", Seed::Hashed(Hash { buf: [1, 2, 3, 4, 5, 6], used: 5 }).as_ref());
    println!("{:?}", Seed::Random([7, 8, 9, 10]).as_ref());
    let some = vec![Some(1), None];
    println!("{:?} {:?}", Certs::Owned { certs: [Some(3), None, Some(4)], used: 2 }.all(), Certs::Borrowed(&some).all());
}
