//@ gap: a value that keeps a reference beside what it owns, or a `&mut`, taken out of its place
// An enum that either lends its parts or owns them, made to own them where it stands: time's `make_owned_in_place`.
#[derive(Clone, Debug)]
enum Item<'a> {
    Day(u8),
    Lent(&'a [Item<'a>]),
    Owned(Box<[Item<'a>]>),
    Maybe { format: bool, item: Box<Item<'a>> },
}

impl<'a> Item<'a> {
    fn into_owned(mut self) -> Item<'a> {
        self.make_owned_in_place();
        self
    }

    fn make_owned_in_place(&mut self) {
        match self {
            Self::Lent(items) => {
                *self = Self::Owned(items.iter().cloned().map(|item| item.into_owned()).collect());
            }
            Self::Owned(items) => {
                for item in items {
                    item.make_owned_in_place();
                }
            }
            Self::Maybe { format: _, item } => item.make_owned_in_place(),
            Self::Day(_) => {}
        }
    }
}

fn main() {
    let days = [Item::Day(1), Item::Day(2)];
    let mut item = Item::Maybe { format: true, item: Box::new(Item::Lent(&days)) };
    item.make_owned_in_place();
    println!("{item:?}");
}
