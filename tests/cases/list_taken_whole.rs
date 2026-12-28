//! `FromIterator` of a struct that only collects what it is given, whose entries borrow: x509's `RelativeDistinguishedName`.
#[derive(Clone, Debug, PartialEq)]
struct Attribute<'a> {
    kind: u32,
    value: &'a [u8],
}

#[derive(Clone, Debug, PartialEq)]
struct Names<'a> {
    set: Vec<Attribute<'a>>,
    raw: &'a [u8],
}

impl<'a> FromIterator<Attribute<'a>> for Names<'a> {
    fn from_iter<T: IntoIterator<Item = Attribute<'a>>>(iter: T) -> Self {
        let set = iter.into_iter().collect();
        Names { set, raw: &[] }
    }
}

struct Numbers {
    all: Vec<u32>,
}

impl FromIterator<u32> for Numbers {
    fn from_iter<T: IntoIterator<Item = u32>>(iter: T) -> Self {
        let mut all: Vec<u32> = iter.into_iter().collect();
        all.push(0);
        Numbers { all }
    }
}

fn names(bytes: &[u8]) -> Names<'_> {
    bytes.chunks(3).enumerate().map(|(i, value)| Attribute { kind: i as u32, value }).collect()
}

fn main() {
    let bytes = vec![1u8, 2, 3, 4, 5, 6, 7];
    let made = names(&bytes);
    println!("{made:?}");
    let listed: Names = Names::from_iter(vec![Attribute { kind: 9, value: &bytes[2..4] }]);
    println!("{} {:?} {}", listed.set.len(), listed.set[0].value, listed.raw.len());
    let numbers: Numbers = (1..4).collect();
    println!("{:?}", numbers.all);
}
