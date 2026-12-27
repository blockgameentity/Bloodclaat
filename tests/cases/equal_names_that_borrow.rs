// `==` of two enums that borrow what they name, made by a method each time, as h2's `header.name() == other.name()`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct HeaderName(String);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
enum Name<'a> {
    Field(&'a HeaderName),
    Authority,
    Path,
}

#[derive(Clone, Debug)]
enum Header {
    Field { name: HeaderName, value: String },
    Authority(String),
    Path(String),
}

impl Header {
    fn name(&self) -> Name<'_> {
        match *self {
            Header::Field { ref name, .. } => Name::Field(name),
            Header::Authority(..) => Name::Authority,
            Header::Path(..) => Name::Path,
        }
    }
}

struct Slot {
    header: Header,
}

struct Table {
    slots: Vec<Slot>,
}

impl Table {
    fn find(&self, header: Header) -> Option<usize> {
        let mut probe = 0;
        loop {
            if probe >= self.slots.len() {
                return None;
            }
            if self.slots[probe].header.name() == header.name() {
                return Some(probe);
            }
            probe += 1;
        }
    }
}

fn main() {
    let field = |n: &str, v: &str| Header::Field { name: HeaderName(n.into()), value: v.into() };
    let table = Table { slots: vec![Slot { header: Header::Path("/".into()) }, Slot { header: field("host", "a") }, Slot { header: field("te", "b") }] };
    println!("{:?} {:?}", table.find(field("te", "c")), table.find(field("tee", "c")));
    println!("{:?} {:?}", table.find(Header::Authority("x".into())), table.find(Header::Path("/a".into())));
    println!("{:?}", table.slots[1].header);
}
