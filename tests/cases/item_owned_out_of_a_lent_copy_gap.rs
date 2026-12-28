//@ gap: a function that takes itself over a copy which lends an item's own list
// An owned value made item by item from a copy that lends the item's own list, as the `time` crate does with its descriptions.
#[derive(Debug)]
enum Item<'a> { Literal(&'a str), Own(String), Borrowed(&'a [Item<'a>]), Compound(Box<[Item<'a>]>) }
impl Item<'_> {
    fn into_owned(self) -> Item<'static> {
        match self {
            Item::Literal(text) => Item::Own(text.to_owned()),
            Item::Own(text) => Item::Own(text),
            Item::Borrowed(items) => Item::Compound(items.iter().map(|i| i.copy().into_owned()).collect()),
            Item::Compound(items) => Item::Compound(items.iter().map(|i| i.copy().into_owned()).collect()),
        }
    }
    fn copy(&self) -> Item<'_> {
        match self {
            Item::Literal(text) => Item::Literal(text),
            Item::Own(text) => Item::Literal(text),
            Item::Borrowed(items) => Item::Borrowed(items),
            Item::Compound(items) => Item::Borrowed(items),
        }
    }
}
fn nest<'a>(items: Vec<Item<'a>>) -> Item<'a> {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item,
        Err(items) => Item::Compound(items.into_boxed_slice()),
    }
}
fn nest_owned(items: Vec<Item<'_>>) -> Item<'static> {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item.into_owned(),
        Err(items) => Item::Compound(items.into_iter().map(Item::into_owned).collect()),
    }
}

fn main() {
    let text = String::from("year month");
    let (a, b) = text.split_once(' ').unwrap();
    println!("{:?}", nest(vec![Item::Literal(a)]));
    println!("{:?}", nest(vec![Item::Literal(a), nest(vec![Item::Literal(b), Item::Own(String::from("-"))])]));
    println!("{:?} {:?}", nest_owned(vec![Item::Literal(b)]), nest_owned(vec![Item::Literal(b), Item::Literal(a)]));
    println!("{:?}", nest_owned(vec![]));
}
