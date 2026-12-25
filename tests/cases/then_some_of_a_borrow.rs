//! `then_some` of what is only borrowed: a constant, a field of `self`, and a block.

use std::ffi::CStr;

const NAME: &CStr = c"a_name";

struct Module {
    inline: bool,
    words: Vec<u32>,
}

impl Module {
    fn inline_code(&self) -> Option<&[u32]> {
        self.inline.then_some(&self.words)
    }
}

fn named(yes: bool) -> Option<&'static CStr> {
    yes.then_some(NAME)
}

fn found(names: &[&str]) -> Option<&'static CStr> {
    names.contains(&"a").then_some({
        let other = NAME;
        other
    })
}

pub fn run() -> String {
    let m = Module { inline: true, words: vec![1, 2] };
    let n = Module { inline: false, words: vec![] };
    format!("{:?} {:?} {:?} {:?} {:?} {:?}", m.inline_code(), n.inline_code(), named(true), named(false), found(&["a"]), found(&["b"]))
}
