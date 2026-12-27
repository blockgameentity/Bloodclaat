//@ gap: a value whose copy still lends a list of references, taken out of its place
// A reader that keeps `Option<&'static Shape>`, whose shapes list others, replaced for a call and put back.
pub struct Shape {
    name: &'static str,
    members: Members,
}

pub enum Members {
    None,
    Struct { members: &'static [&'static Shape] },
}

pub struct Reader<'a> {
    input: &'a [u8],
    shape: Option<&'static Shape>,
}

impl<'a> Reader<'a> {
    fn with<R>(&mut self, shape: Option<&'static Shape>, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::replace(&mut self.shape, shape);
        let r = f(self);
        self.shape = saved;
        r
    }
    fn known(&self) -> usize {
        self.input.len()
            + match self.shape {
                Some(Shape { members: Members::Struct { members }, .. }) => members.len(),
                Some(s) => s.name.len(),
                None => 0,
            }
    }
}

pub fn run() -> String {
    let mut r = Reader { input: b"abc", shape: None };
    let within = r.with(None, |r| r.known());
    format!("{within} {}", r.known())
}
