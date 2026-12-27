//! An iterator over numbers that lends the item each stands for, as roxmltree's NamespaceIter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Text<'input> {
    Lent(&'input str),
    Owned(std::sync::Arc<str>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Namespace<'input> {
    name: Option<&'input str>,
    uri: Text<'input>,
}

#[derive(Default)]
struct Namespaces<'input> {
    values: Vec<Namespace<'input>>,
    order: Vec<Idx>,
}

#[derive(Clone, Copy, Debug)]
struct Idx(u16);

impl<'input> Namespaces<'input> {
    fn get(&self, idx: Idx) -> &Namespace<'input> {
        &self.values[idx.0 as usize]
    }
}

pub struct Document<'input> {
    namespaces: Namespaces<'input>,
}

pub struct Iter<'a, 'input> {
    doc: &'a Document<'input>,
    namespaces: core::slice::Iter<'a, Idx>,
}

impl<'a, 'input> Iterator for Iter<'a, 'input> {
    type Item = &'a Namespace<'input>;
    fn next(&mut self) -> Option<Self::Item> {
        self.namespaces.next().map(|idx| self.doc.namespaces.get(*idx))
    }
}

impl<'a, 'input> DoubleEndedIterator for Iter<'a, 'input> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.namespaces.next_back().map(|idx| self.doc.namespaces.get(*idx))
    }
}

impl<'input> Document<'input> {
    pub fn iter<'a>(&'a self) -> Iter<'a, 'input> {
        Iter { doc: self, namespaces: self.namespaces.order.iter() }
    }
}

pub fn run() -> String {
    let source = String::from("svg xlink");
    let mut all = Namespaces::default();
    for (i, name) in source.split(' ').enumerate() {
        let uri = if i == 0 { Text::Lent(name) } else { Text::Owned("other".into()) };
        all.values.push(Namespace { name: if i == 0 { None } else { Some(name) }, uri });
        all.order.push(Idx(i as u16));
    }
    all.order.push(Idx(0));
    let doc = Document { namespaces: all };
    let mut iter = doc.iter();
    let last = iter.next_back().map(|n| n.uri.clone());
    let found = doc.iter().find(|n| n.name == Some("xlink"));
    let names: Vec<_> = iter.map(|n| n.name.unwrap_or("-")).collect();
    format!("{last:?} {found:?} {names:?}")
}
