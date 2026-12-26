//@ gap: a value that keeps a reference beside what it owns, or a `&mut`, taken out of its place
//! A `&mut` taken out of the field that keeps it: a copy would lose what is written through it.
pub struct Element<'a> {
    doc: Option<&'a mut String>,
}

impl<'a> Element<'a> {
    fn finish(&mut self) {
        if let Some(doc) = self.doc.take() {
            doc.push('>');
        }
    }
}

pub fn run() -> String {
    let mut out = String::from("<a");
    {
        let mut e = Element { doc: Some(&mut out) };
        e.finish();
        e.finish();
    }
    out
}
