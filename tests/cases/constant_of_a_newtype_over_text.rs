//! A constant that is what a function lends, as glib's `&GStr` constants.
struct Name {
    text: &'static str,
}

struct Names {
    first: Name,
}

static ALL: Names = Names { first: Name { text: "first" } };

impl Names {
    const fn head(&self) -> &Name {
        &self.first
    }
}

const HEAD: &Names = &Names { first: Name { text: "head" } };
const FIRST: &Name = HEAD.head();

pub fn run() -> String {
    let n: &Name = FIRST;
    format!("{} {} {}", n.text.len(), FIRST.text, ALL.first.text)
}
