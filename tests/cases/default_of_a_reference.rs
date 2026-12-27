// `impl Default for &T` that hands on what a function lends for ever, as icu_provider's `&DataMarkerAttributes`.
#[derive(PartialEq, Eq, Debug)]
struct Attributes {
    value: String,
    marks: Vec<u8>,
}

static NONE: Attributes = Attributes { value: String::new(), marks: Vec::new() };

impl Attributes {
    fn empty() -> &'static Self {
        &NONE
    }
}

impl Default for &Attributes {
    fn default() -> Self {
        Attributes::empty()
    }
}

fn shown(a: Option<&Attributes>) -> usize {
    a.unwrap_or_default().value.len()
}

fn main() {
    let some = Attributes { value: "abc".into(), marks: vec![1] };
    let none: &Attributes = Default::default();
    println!("{} {}", none.value.len(), *none == some);
    println!("{} {} {}", shown(None), shown(Some(&some)), some.marks.len());
}
