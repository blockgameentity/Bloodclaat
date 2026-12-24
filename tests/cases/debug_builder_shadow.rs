// A builder that takes the formatter's own name.
use std::fmt;

struct Entry {
    name: &'static str,
    kind: u8,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut f = f.debug_struct("Entry");
        f.field("name", &self.name);
        f.field("kind", &self.kind);
        f.finish()
    }
}

fn main() {
    let e = Entry { name: "x", kind: 3 };
    println!("{:?}", e);
    println!("{:#?}", e);
}
