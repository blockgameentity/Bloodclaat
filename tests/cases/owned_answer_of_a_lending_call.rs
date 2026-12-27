// A call that lends, answered by a function that hands out a value: a generic `&T` given a struct
// over a list, as icu_collections' `str_list`, and the `Default` of a reference, as icu_provider's.
#[derive(Debug, PartialEq)]
struct Bytes<'a> {
    all: &'a [u8],
}

trait Part {
    fn part(from: &Whole) -> &Self;
}

struct Whole {
    name: Name,
    size: Size,
}

#[derive(Debug, PartialEq, Eq)]
struct Name {
    text: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Size(u32);

impl Part for Name {
    fn part(from: &Whole) -> &Self {
        &from.name
    }
}

impl Part for Size {
    fn part(from: &Whole) -> &Self {
        &from.size
    }
}

impl Whole {
    fn field<T: Part>(&self, index: usize) -> &T {
        assert!(index < 2);
        T::part(self)
    }
    fn name(&self) -> &Name {
        self.field::<Name>(0)
    }
    fn size(&self) -> &Size {
        self.field::<Size>(1)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Attributes {
    value: u32,
}

static EMPTY: Attributes = Attributes { value: 7 };

impl Attributes {
    const fn empty() -> &'static Self {
        &EMPTY
    }
}

impl Default for &Attributes {
    fn default() -> Self {
        Attributes::empty()
    }
}

fn main() {
    let whole = Whole { name: Name { text: "a".into() }, size: Size(3) };
    println!("{:?} {:?}", whole.name(), whole.size());
    let none: &Attributes = Default::default();
    println!("{none:?} {}", none == Attributes::empty());
    println!("{:?}", Bytes { all: &[1, 2] });
}
