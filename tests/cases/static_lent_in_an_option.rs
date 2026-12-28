//! A reference to a constant that a function makes, kept in an `Option` of a struct, as icu_normalizer's
//! `supplementary_tables`. One of the methods prints.
#[derive(Debug)]
struct Units<'data> {
    all: &'data [u8],
}

impl<'data> Units<'data> {
    const fn made(all: &'data [u8]) -> Self {
        Units { all }
    }
}

#[derive(Debug)]
struct Tables<'data> {
    low: Units<'data>,
    high: Units<'data>,
}

struct Baked;

impl Baked {
    const PLAIN: &'static Tables<'static> = &Tables { low: Units::made(b"\x01\x02\xff"), high: Units::made(b"") };
    const MORE: &'static Tables<'static> = &Tables { low: Units::made(b"\x28\xfe"), high: Units::made(b"\xf0") };
}

#[derive(Debug)]
struct Normalizer<'a> {
    tables: &'a Tables<'a>,
    more: Option<&'a Tables<'a>>,
    cap: u8,
}

impl Normalizer<'static> {
    const fn plain() -> Self {
        Normalizer { tables: Baked::PLAIN, more: None, cap: 1 }
    }

    fn full() -> Self {
        println!("full");
        Normalizer { tables: Baked::PLAIN, more: Some(Baked::MORE), cap: 2 }
    }
}

fn total(t: &Tables) -> u32 {
    t.low.all.iter().chain(t.high.all.iter()).map(|n| *n as u32).sum()
}

impl<'a> Normalizer<'a> {
    fn sum(&self) -> u32 {
        let more = if let Some(t) = &self.more { total(t) } else { 0 };
        total(self.tables) + more
    }

    fn high(&self) -> usize {
        self.more.map_or(0, |t| t.high.all.len())
    }
}

fn main() {
    let low = vec![7u8];
    let own = Tables { low: Units::made(&low), high: Units::made(&low[..0]) };
    let mixed = Normalizer { tables: &own, more: Some(&own), cap: 3 };
    for n in [Normalizer::plain(), Normalizer::full(), mixed] {
        println!("{} {} {}", n.sum(), n.cap, n.high());
    }
}
