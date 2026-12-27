// The one item of a list, taken out by `<[T; 1]>::try_from` and handed on by value, as time's `items_to_v3_owned`.
#[derive(Clone, Debug, PartialEq)]
enum Item {
    Text(String),
    All(Vec<Item>),
}

impl Item {
    fn into_owned(self) -> Item {
        match self {
            Item::Text(t) => Item::Text(t + "!"),
            all => all,
        }
    }
}

fn one(items: Vec<Item>) -> Item {
    match <[_; 1]>::try_from(items) {
        Ok([item]) => item.into_owned(),
        Err(items) => Item::All(items.into_iter().map(|i| i.into_owned()).collect()),
    }
}

fn joined([a, b]: [Item; 2]) -> Vec<Item> {
    vec![b.into_owned(), a.into_owned()]
}

fn main() {
    println!("{:?}", one(vec![Item::Text("a".into())]));
    println!("{:?}", one(vec![Item::Text("a".into()), Item::Text("b".into())]));
    println!("{:?}", one(vec![]));
    println!("{:?}", joined([Item::Text("x".into()), Item::Text("y".into())]));
}
