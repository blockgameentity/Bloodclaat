//@ gap: a `&mut dyn` given for the type parameter behind a `&mut` field
//@ gap: a struct that holds a `&mut` kept where it is not handed back
//@ gap-beside: Reader
// A struct over `&mut R`, `R` a `dyn` in one place and a type in another. What reads the `dyn`
// one is written over a handle; only making one is not.
trait Entries {
    fn entry(&mut self, at: u32) -> Option<u32>;
}

struct Values {
    list: Vec<u32>,
    asked: u32,
}

impl Entries for Values {
    fn entry(&mut self, at: u32) -> Option<u32> {
        self.asked += 1;
        self.list.get(at as usize).copied()
    }
}

struct Reader<'a, R: Entries + ?Sized> {
    from: &'a mut R,
    first: &'a u32,
}

impl<'a, R: Entries + ?Sized> Reader<'a, R> {
    fn next(&mut self, by: u32) -> Option<u32> {
        self.from.entry(*self.first + by)
    }
}

struct Outer<'a> {
    inner: Reader<'a, dyn Entries>,
}

impl Outer<'_> {
    fn both(&mut self) -> u32 {
        self.inner.next(0).unwrap_or(100) + self.inner.next(1).unwrap_or(1000)
    }
}

fn through_dyn(values: &mut Values, first: &u32) -> u32 {
    let mut outer = Outer { inner: Reader { from: values, first } };
    outer.both()
}

fn one_dyn(values: &mut Values, first: &u32) -> Option<u32> {
    let mut reader: Reader<dyn Entries> = Reader { from: values, first };
    reader.next(1)
}

fn main() {
    let mut values = Values { list: vec![5, 6, 7], asked: 0 };
    let first = 1;
    let mut reader = Reader { from: &mut values, first: &first };
    println!("{:?} {:?}", reader.next(0), reader.next(4));
    println!("{}", values.asked);
    println!("{}", through_dyn(&mut values, &first));
    println!("{:?}", one_dyn(&mut values, &first));
    println!("{}", values.asked);
}
