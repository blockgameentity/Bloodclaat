// Tables of names and of the ranges each stands for, as `regex-syntax` keeps Unicode's: a constant of
// constants, given to a function and kept in a struct.
type Range = &'static [(char, char)];

pub const DIGIT: &'static [(char, char)] = &[('0', '9')];
pub const LETTER: &'static [(char, char)] = &[('A', 'Z'), ('a', 'z')];
pub const NONE: &'static [(char, char)] = &[];
pub const BY_NAME: &'static [(&'static str, &'static [(char, char)])] = &[("Digit", DIGIT), ("Letter", LETTER), ("None", NONE)];
pub const OTHERS: &'static [(&'static str, &'static [(char, char)])] = &[("Digit", DIGIT)];
pub const FOLDING: &'static [(char, &'static [char])] = &[('K', &['k', '\u{212a}']), ('a', &['A'])];

fn property_set(name_map: &'static [(&'static str, Range)], canonical: &'static str) -> Option<Range> {
    name_map.binary_search_by_key(&canonical, |x| x.0).ok().map(|i| name_map[i].1)
}

fn ages(least: usize) -> impl Iterator<Item = (&'static str, Range)> {
    BY_NAME.iter().copied().filter(move |(_, r)| r.len() >= least)
}

struct Folder {
    table: &'static [(char, &'static [char])],
    last: Option<char>,
    next: usize,
}

impl Folder {
    fn new() -> Result<Folder, ()> {
        Ok(Folder { table: FOLDING, last: None, next: 0 })
    }
    fn mapping(&mut self, c: char) -> &'static [char] {
        if let Some(last) = self.last {
            assert!(last < c, "got {c} after {last}");
        }
        self.last = Some(c);
        if self.next >= self.table.len() {
            return &[];
        }
        match self.table.binary_search_by_key(&c, |&(at, _)| at) {
            Err(i) => {
                self.next = i;
                &[]
            }
            Ok(i) => {
                self.next = i + 1;
                self.table[i].1
            }
        }
    }
    fn overlaps(&self, start: char, end: char) -> bool {
        self.table.iter().any(|&(c, _)| start <= c && c <= end)
    }
}

fn main() {
    for name in ["Digit", "Letter", "None", "What"] {
        println!("{name} {:?} {:?}", property_set(BY_NAME, name), property_set(OTHERS, name).map(|r| r.len()));
    }
    println!("{:?}", ages(1).map(|(n, r)| (n, r.len())).collect::<Vec<_>>());
    let mut f = Folder::new().unwrap();
    println!("{} {}", f.overlaps('J', 'L'), f.overlaps('b', 'c'));
    for c in ['A', 'K', 'a', 'z'] {
        println!("{c} {:?}", f.mapping(c));
    }
}
