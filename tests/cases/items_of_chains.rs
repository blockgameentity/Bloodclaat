//! An iterator of iterators that both map, given to a function over what they yield, as the names of
//! regex-automata's capture groups; `Arc::from` given to `map`; and a bit set in an array of `u128`.
use std::sync::Arc;

struct Groups {
    names: Vec<Vec<Option<Arc<str>>>>,
}

fn count<P, G, N>(all: P) -> Result<Vec<String>, usize>
where
    P: IntoIterator<Item = G>,
    G: IntoIterator<Item = Option<N>>,
    N: AsRef<str>,
{
    let mut out = Vec::new();
    for (at, groups) in all.into_iter().enumerate() {
        let mut groups = groups.into_iter().enumerate();
        match groups.next() {
            None | Some((_, Some(_))) => return Err(at),
            Some((_, None)) => {}
        }
        for (n, name) in groups {
            out.push(match name {
                Some(name) => format!("{at}.{n}={}", name.as_ref()),
                None => format!("{at}.{n}"),
            });
        }
    }
    Ok(out)
}

impl Groups {
    fn add(&mut self, at: usize, name: Option<&str>) {
        let name = name.map(Arc::from);
        if self.names.len() <= at {
            self.names.resize(at + 1, vec![]);
        }
        self.names[at].push(name);
    }

    fn counted(&self) -> Result<Vec<String>, usize> {
        count(self.names.iter().map(|x| x.iter().map(|y| y.as_ref())))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bits([u128; 2]);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bytes {
    bits: Bits,
}

impl Bytes {
    fn add(&mut self, byte: u8) {
        let bucket = byte / 128;
        let bit = byte % 128;
        self.bits.0[usize::from(bucket)] |= 1 << bit;
    }

    fn remove(&mut self, byte: u8) {
        let bucket = byte / 128;
        let bit = byte % 128;
        self.bits.0[usize::from(bucket)] &= !(1 << bit);
    }

    fn contains(&self, byte: u8) -> bool {
        let bucket = byte / 128;
        let bit = byte % 128;
        self.bits.0[usize::from(bucket)] & (1 << bit) > 0
    }
}

fn main() {
    let mut groups = Groups { names: vec![] };
    println!("{:?}", groups.counted());
    groups.add(0, None);
    groups.add(0, Some("year"));
    groups.add(0, None);
    groups.add(1, None);
    println!("{:?}", groups.counted());
    groups.add(3, None);
    println!("{:?}", groups.counted());
    groups.add(2, Some("first"));
    println!("{:?}", groups.counted());

    let mut bytes = Bytes::default();
    for b in [0, 1, 63, 64, 127, 128, 200, 255] {
        bytes.add(b);
    }
    bytes.remove(64);
    bytes.remove(65);
    println!("{:?}", (0..=255u8).filter(|b| bytes.contains(*b)).collect::<Vec<_>>());
    println!("{:?}", bytes);
}
