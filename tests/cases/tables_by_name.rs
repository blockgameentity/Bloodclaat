// Tables found by name, as regex-syntax's: a constant list of pairs whose second part is another
// constant list, handed to a function that lends one of them.
type Range = &'static [(char, char)];

mod tables {
    pub mod breaks {
        pub const BY_NAME: &'static [(&'static str, &'static [(char, char)])] =
            &[("ATerm", ATERM), ("CR", CR), ("Lower", LOWER)];

        pub const ATERM: &'static [(char, char)] = &[('.', '.'), ('\u{2024}', '\u{2024}')];
        pub const CR: &'static [(char, char)] = &[('\r', '\r')];
        pub const LOWER: &'static [(char, char)] = &[('a', 'z'), ('\u{aa}', '\u{aa}'), ('µ', 'µ')];
    }
}

pub const FOLDS: &'static [(char, &'static [char])] = &[('A', &['a']), ('K', &['k', '\u{212a}'])];

struct Folder {
    table: &'static [(char, &'static [char])],
    next: usize,
}

impl Folder {
    fn new() -> Folder {
        Folder { table: FOLDS, next: 0 }
    }

    fn mapping(&mut self, c: char) -> &'static [char] {
        match self.table.binary_search_by_key(&c, |&(c1, _)| c1) {
            Ok(i) => {
                self.next = i + 1;
                self.table[i].1
            }
            Err(i) => {
                self.next = i;
                &[]
            }
        }
    }
}

fn property_set(name_map: &'static [(&'static str, Range)], canonical: &str) -> Option<Range> {
    name_map
        .binary_search_by_key(&canonical, |x| x.0)
        .ok()
        .map(|i| name_map[i].1)
}

fn class(ranges: &[(char, char)]) -> Vec<(u32, u32)> {
    ranges.iter().map(|&(s, e)| (s as u32, e as u32)).collect()
}

fn find(name: &str) -> Result<Vec<(u32, u32)>, String> {
    match name {
        "Any" => Ok(class(&[('\0', '\u{10FFFF}')])),
        name => {
            use tables::breaks::BY_NAME;
            property_set(BY_NAME, name).map(class).ok_or(format!("no {name}"))
        }
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for name in ["ATerm", "CR", "Lower", "Upper", "Any"] {
        match find(name) {
            Ok(ranges) => out.push_str(&format!("{name}: {ranges:?}\n")),
            Err(e) => out.push_str(&format!("{name}: {e}\n")),
        }
    }
    let mut folder = Folder::new();
    for c in ['A', 'B', 'K'] {
        out.push_str(&format!("{c} {:?} {}\n", folder.mapping(c), folder.next));
    }
    out
}
