// `impl Default for &Name` and a derived `Default` that asks for it, as icu_provider's `DataIdentifierBorrowed`. A field lent to
// no one has no default in Blood.
//@ gap: default
#[derive(Debug, PartialEq)]
struct Name {
    text: String,
    size: usize,
}

static EMPTY: Name = Name { text: String::new(), size: 0 };

impl Default for &Name {
    fn default() -> Self {
        &EMPTY
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Identifier<'a> {
    name: &'a Name,
    at: u32,
}

#[derive(Debug, Default)]
struct Request<'a> {
    id: Identifier<'a>,
    silent: bool,
}

fn main() {
    let none = Identifier::default();
    println!("{:?} {}", none, none.name.text.is_empty());
    println!("{:?}", Request::default().id.at);
    let own = Name { text: "a".to_string(), size: 1 };
    let given = Identifier { name: &own, ..Default::default() };
    println!("{} {} {}", given.name.size, given.at, *given.name == own);
}
