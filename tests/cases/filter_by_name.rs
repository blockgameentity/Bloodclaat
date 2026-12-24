// An iterator a trait names as its associated type, a filter of a slice by a named function: walked
// where it is made, and handed on as a value.
mod attr {
    use std::iter;
    use std::slice;

    pub enum Style { Outer, Inner }
    pub struct Attr { pub style: Style, pub name: u32 }

    pub(crate) trait Filters<'a> {
        type Ret: Iterator<Item = &'a Attr>;
        fn outer(self) -> Self::Ret;
        fn inner(self) -> Self::Ret;
    }

    impl<'a> Filters<'a> for &'a [Attr] {
        type Ret = iter::Filter<slice::Iter<'a, Attr>, fn(&&Attr) -> bool>;
        fn outer(self) -> Self::Ret {
            fn is_outer(a: &&Attr) -> bool { match a.style { Style::Outer => true, Style::Inner => false } }
            self.iter().filter(is_outer)
        }
        fn inner(self) -> Self::Ret {
            fn is_inner(a: &&Attr) -> bool { match a.style { Style::Inner => true, Style::Outer => false } }
            self.iter().filter(is_inner)
        }
    }
}

use attr::{Attr, Filters, Style};

trait Put { fn put(&self, out: &mut Vec<u32>); }
impl Put for &Attr { fn put(&self, out: &mut Vec<u32>) { out.push(self.name) } }

fn handed<T>(_it: T) -> u32 { 1 }

struct Item { attrs: Vec<Attr> }

fn main() {
    let item = Item { attrs: vec![Attr { style: Style::Outer, name: 1 }, Attr { style: Style::Inner, name: 2 }, Attr { style: Style::Outer, name: 3 }] };
    let mut out = Vec::new();
    for a in item.attrs.outer() { out.push(a.name); }
    println!("{:?}", out);
    for a in item.attrs.inner() { a.put(&mut out) }
    println!("{}", handed(item.attrs.outer()) + handed(item.attrs.inner()));
    println!("{:?}", out);
}
