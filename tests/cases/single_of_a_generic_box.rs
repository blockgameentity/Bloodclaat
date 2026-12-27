// `Option<&T>` of a generic method, answered as `Option<&Tag>` where `Tag` is Copy, as icu_locale_core's
// `Value::as_single_subtag`.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Tag([u8; 4]);

struct Short<T> {
    items: Vec<T>,
}

impl<T> Short<T> {
    fn single(&self) -> Option<&T> {
        if self.items.len() == 1 { self.items.first() } else { None }
    }
}

struct Value(Short<Tag>);

impl Value {
    fn as_single(&self) -> Option<&Tag> {
        self.0.single()
    }
}

fn main() {
    let one = Value(Short { items: vec![Tag(*b"true")] });
    let two = Value(Short { items: vec![Tag(*b"abcd"), Tag(*b"efgh")] });
    println!("{:?} {:?}", one.as_single(), two.as_single().is_none());
    println!("{:?}", one.as_single().map(|t| t.0[0]));
}
