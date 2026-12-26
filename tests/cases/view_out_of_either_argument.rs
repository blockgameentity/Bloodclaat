//! A `&` answered out of one argument or the other, by the arm of a `match`, as h2's `Table::resolve`.
use std::collections::VecDeque;

#[derive(Debug)]
pub enum Header {
    Named(String),
    Path(Vec<u8>),
}

pub struct Slot {
    header: Header,
}

pub enum Index {
    Indexed(usize, Header),
    Inserted(usize),
    NotIndexed(Header),
}

pub struct Table {
    slots: VecDeque<Slot>,
}

impl Table {
    pub fn resolve<'a>(&'a self, index: &'a Index) -> &'a Header {
        match *index {
            Index::Indexed(_, ref h) => h,
            Index::Inserted(at) => &self.slots[at].header,
            Index::NotIndexed(ref h) => h,
        }
    }
}

fn main() {
    let mut table = Table { slots: VecDeque::new() };
    table.slots.push_back(Slot { header: Header::Path(vec![1, 2]) });
    for index in [Index::Indexed(3, Header::Named("a".to_string())), Index::Inserted(0), Index::NotIndexed(Header::Named("b".to_string()))] {
        println!("{:?}", table.resolve(&index));
    }
}
