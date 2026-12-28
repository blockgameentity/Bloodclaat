// A list of one item answers that item, any other list goes whole into the answer, as the `time` crate nests its descriptions.
#[derive(Debug)]
enum Item<'a> { Literal(&'a str), Compound(Box<[Item<'a>]>) }
#[derive(Debug)]
enum Own { Literal(String), Compound(Box<[Own]>) }
impl<'a> From<Item<'a>> for Own {
    fn from(item: Item<'a>) -> Self {
        match item {
            Item::Literal(text) => Own::Literal(text.to_owned()),
            Item::Compound(items) => Own::Compound(items.into_vec().into_iter().map(Own::from).collect()),
        }
    }
}
fn nest<'a>(items: Vec<Item<'a>>) -> Item<'a> {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item,
        Err(items) => Item::Compound(items.into_boxed_slice()),
    }
}
fn nest_owned(items: Vec<Item<'_>>) -> Own {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item.into(),
        Err(items) => Own::Compound(items.into_iter().map(Own::from).collect()),
    }
}

fn main() {
    let text = String::from("year month");
    let (a, b) = text.split_once(' ').unwrap();
    println!("{:?}", nest(vec![Item::Literal(a)]));
    println!("{:?}", nest(vec![Item::Literal(a), nest(vec![Item::Literal(b), Item::Literal("-")])]));
    println!("{:?} {:?}", nest_owned(vec![Item::Literal(b)]), nest_owned(vec![Item::Literal(b), Item::Literal(a)]));
    println!("{:?}", nest_owned(vec![]));
}
