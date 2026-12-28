//! An iterator of the program over a `slice::Iter` it keeps, whose items are structs that keep what the slice lends.
#[derive(Debug, Clone, PartialEq)]
struct Data {
    name: String,
    n: u32,
}

#[derive(Debug)]
struct Doc {
    title: String,
    all: Vec<Data>,
}

#[derive(Clone)]
struct Attrs<'a> {
    doc: &'a Doc,
    attrs: std::slice::Iter<'a, Data>,
}

#[derive(Debug, Clone, Copy)]
struct Attr<'a> {
    doc: &'a Doc,
    data: &'a Data,
}

impl<'a> Attr<'a> {
    fn name(&self) -> &'a str {
        &self.data.name
    }
    fn place(&self) -> String {
        format!("{}/{}={}", self.doc.title, self.name(), self.data.n)
    }
}

impl Doc {
    fn attrs(&self) -> Attrs<'_> {
        Attrs {
            doc: self,
            attrs: self.all.iter(),
        }
    }
}

impl<'a> Iterator for Attrs<'a> {
    type Item = Attr<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.attrs.next().map(|attr| Attr {
            doc: self.doc,
            data: attr,
        })
    }
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.attrs.nth(n).map(|attr| Attr {
            doc: self.doc,
            data: attr,
        })
    }
}

impl DoubleEndedIterator for Attrs<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.attrs.next_back().map(|attr| Attr {
            doc: self.doc,
            data: attr,
        })
    }
}

pub fn run() -> String {
    let doc = Doc {
        title: "t".to_string(),
        all: ["a", "b", "c", "d", "e"]
            .iter()
            .zip(1..)
            .map(|(s, n)| Data {
                name: s.to_string(),
                n,
            })
            .collect(),
    };
    let mut walk = doc.attrs();
    let (one, three) = (walk.next(), walk.nth(1));
    let last = walk.next_back();
    let kept: Vec<String> = doc
        .attrs()
        .filter(|a| a.data.n % 2 == 1)
        .map(|a| a.place())
        .collect();
    format!(
        "{:?} {:?} {:?} {:?} {kept:?}",
        one.map(|a| a.place()),
        three.map(|a| a.place()),
        last.map(|a| a.place()),
        walk.next().map(|a| a.place()),
    )
}
