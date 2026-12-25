//! A trait whose method lends a slice out of `&self`, in an `Option`: one implementation remembers
//! the names it is given, as the name storage of an archive does, the other always has the same one.

trait Names {
    fn previous(&self, at: usize) -> Option<&[u8]>;
    fn remember(&mut self, at: usize, name: &[u8]);
}

struct Owned {
    previous: [Vec<u8>; 4],
}

struct Fixed {
    name: Vec<u8>,
}

impl Names for Owned {
    fn previous(&self, at: usize) -> Option<&[u8]> {
        let previous = &self.previous[at];
        (!previous.is_empty()).then_some(previous)
    }

    fn remember(&mut self, at: usize, name: &[u8]) {
        let previous = &mut self.previous[at];
        previous.clear();
        previous.extend_from_slice(name);
    }
}

impl Names for Fixed {
    fn previous(&self, _at: usize) -> Option<&[u8]> {
        Some(&self.name)
    }

    fn remember(&mut self, _at: usize, _name: &[u8]) {}
}

struct Walk<N> {
    names: N,
}

fn check(entry: &[u8], previous: Option<&[u8]>) -> bool {
    previous.is_none_or(|before| entry > before)
}

impl<N: Names> Walk<N> {
    fn visit(&mut self, at: usize, entry: &[u8]) {
        println!("{at}: {}", check(entry, self.names.previous(at)));
        self.names.remember(at, entry);
    }
}

fn walk<N: Names>(names: N, entries: &[&[u8]]) {
    let mut walk = Walk { names };
    for (i, entry) in entries.iter().enumerate() {
        walk.visit(i % 2, entry);
    }
}

fn main() {
    let entries: [&[u8]; 5] = [b"a", b"b", b"c", b"a", b"e"];
    walk(Owned { previous: [Vec::new(), Vec::new(), Vec::new(), Vec::new()] }, &entries);
    walk(Fixed { name: b"b".to_vec() }, &entries);
}
