// A constructor lends a static table, or part of what it is given, in the struct it answers, as icu's `...Borrowed` types do.
struct Table { ends: &'static [u16], fallback: u8 }
static LETTERS: Table = Table { ends: &[10, 20, 700], fallback: 3 };
#[derive(Clone, Copy)]
struct Borrowed<'a> { table: &'a Table, extra: Option<&'a Table> }
impl Borrowed<'static> {
    fn new() -> Self { Borrowed { table: &LETTERS, extra: None } }
    fn both() -> Self { Borrowed { table: &LETTERS, extra: Some(&LETTERS) } }
}
impl Borrowed<'_> {
    fn find(&self, of: u16) -> u8 {
        self.table.ends.iter().position(|&end| of < end).map(|n| n as u8).unwrap_or(self.table.fallback)
    }
}
struct Trie { data: Vec<u16> }
struct Steps<'a> { data: &'a [u16], at: usize }
impl<'a> Steps<'a> { fn new(data: &'a [u16]) -> Self { Steps { data, at: 0 } } }
impl Iterator for Steps<'_> {
    type Item = u16;
    fn next(&mut self) -> Option<u16> { let n = *self.data.get(self.at)?; self.at += 1; Some(n) }
}
impl Trie { fn iter(&self) -> Steps<'_> { Steps::new(&self.data) } }

fn main() {
    let one = Borrowed::new();
    println!("{} {} {}", one.find(5), one.find(500), one.find(9000));
    println!("{}", Borrowed::both().extra.map_or(0, |t| t.ends.len()));
    let trie = Trie { data: vec![4, 5, 6] };
    println!("{:?} {}", trie.iter().collect::<Vec<_>>(), trie.data.len());
}
