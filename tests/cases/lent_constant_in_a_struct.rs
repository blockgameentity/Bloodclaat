// A constructor lends a table that a trait's constant refers to in the struct it answers, as icu's `...Borrowed` types do.
struct Table { ends: &'static [u16], fallback: u8 }
struct Baked;
impl Baked {
    const LETTERS: &'static Table = &Table { ends: &[10, 20, 700], fallback: 3 };
    const DIGITS: &'static Table = &Table { ends: &[1], fallback: 9 };
}
trait Property { const SINGLETON: &'static Table; }
struct Letter;
struct Digit;
impl Property for Letter { const SINGLETON: &'static Table = Baked::LETTERS; }
impl Property for Digit { const SINGLETON: &'static Table = Baked::DIGITS; }

#[derive(Clone, Copy)]
struct Borrowed<'a> { table: &'a Table, extra: Option<&'a Table> }
impl Borrowed<'static> {
    fn new<P: Property>() -> Self { Borrowed { table: P::SINGLETON, extra: None } }
    fn both() -> Self { Borrowed { table: Baked::LETTERS, extra: Some(Baked::DIGITS) } }
}
impl Borrowed<'_> {
    fn find(&self, of: u16) -> u8 {
        self.table.ends.iter().position(|&end| of < end).map(|n| n as u8).unwrap_or(self.table.fallback)
    }
}

fn main() {
    let one = Borrowed::new::<Letter>();
    println!("{} {} {}", one.find(5), one.find(500), one.find(9000));
    println!("{}", Borrowed::new::<Digit>().find(3));
    println!("{}", Borrowed::both().extra.map_or(0, |t| t.ends.len()));
}
