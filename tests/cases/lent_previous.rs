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

fn walk<N: Names>(names: &mut N, entries: &[&[u8]]) {
    for (i, entry) in entries.iter().enumerate() {
        let at = i % 2;
        match names.previous(at) {
            Some(before) if *entry <= before => println!("{at}: out of order after {before:?}"),
            Some(before) => println!("{at}: after {before:?}"),
            None => println!("{at}: first"),
        }
        names.remember(at, entry);
    }
}

fn main() {
    let entries: [&[u8]; 5] = [b"a", b"b", b"c", b"a", b"e"];
    walk(&mut Owned { previous: [Vec::new(), Vec::new(), Vec::new(), Vec::new()] }, &entries);
    walk(&mut Fixed { name: b"b".to_vec() }, &entries);
}
