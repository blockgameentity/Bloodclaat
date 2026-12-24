struct Attr {
    outer: bool,
    id: u32,
}

trait FilterAttrs<'a> {
    type Ret: Iterator<Item = &'a Attr>;
    fn outer(self) -> Self::Ret;
    fn inner(self) -> Self::Ret;
}

impl<'a> FilterAttrs<'a> for &'a [Attr] {
    type Ret = std::iter::Filter<std::slice::Iter<'a, Attr>, fn(&&Attr) -> bool>;

    fn outer(self) -> Self::Ret {
        fn is_outer(attr: &&Attr) -> bool {
            attr.outer
        }
        self.iter().filter(is_outer)
    }

    fn inner(self) -> Self::Ret {
        fn is_inner(attr: &&Attr) -> bool {
            !attr.outer
        }
        self.iter().filter(is_inner)
    }
}

fn append<'a>(into: &mut String, items: impl Iterator<Item = &'a Attr>) {
    for a in items {
        into.push_str(&format!("{};", a.id));
    }
}

fn main() {
    let attrs = vec![Attr { outer: true, id: 1 }, Attr { outer: false, id: 2 }, Attr { outer: true, id: 3 }];
    for a in attrs.outer() {
        println!("outer {}", a.id);
    }
    let ids: Vec<u32> = attrs.inner().map(|a| a.id).collect();
    println!("{ids:?}");
    let mut text = String::new();
    append(&mut text, attrs.outer());
    println!("{text}");
}
