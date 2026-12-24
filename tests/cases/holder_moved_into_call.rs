//! A struct that holds a `&mut`, given by value to a generic function and to a trait method that
//! only use it, as serde_json's `MapAccess` is given to a visitor: the owner sees what was done.
struct Reader {
    at: u32,
}

struct Access<'a> {
    reader: &'a mut Reader,
}

trait Entries {
    fn next(&mut self) -> Option<u32>;
}

impl<'a> Entries for Access<'a> {
    fn next(&mut self) -> Option<u32> {
        if self.reader.at % 4 == 3 {
            return None;
        }
        self.reader.at += 1;
        Some(self.reader.at)
    }
}

trait Visit {
    fn visit<A: Entries>(self, entries: A) -> Result<u32, String>;
}

impl<'a> Access<'a> {
    fn new(reader: &'a mut Reader) -> Access<'a> {
        Access { reader }
    }
}

struct Sum(u32);

/// As serde's `Deserializer`: its methods take `self`, and a holder is one.
trait Source {
    fn take<V: Visit>(self, visitor: V) -> Result<u32, String>;
    fn twice<V: Visit>(self, visitor: V) -> Result<u32, String>;
}

struct Key<'a> {
    reader: &'a mut Reader,
}

impl<'a> Source for Key<'a> {
    fn take<V: Visit>(self, visitor: V) -> Result<u32, String> {
        self.reader.at += 100;
        visitor.visit(Access { reader: &mut *self.reader })
    }
    fn twice<V: Visit>(self, visitor: V) -> Result<u32, String> {
        self.reader.at += 1000;
        self.take(visitor)
    }
}

fn from<D: Source>(source: D) -> Result<u32, String> {
    source.twice(Sum(1_000_000))
}

impl Visit for Sum {
    fn visit<A: Entries>(self, mut entries: A) -> Result<u32, String> {
        let mut total = 0;
        while let Some(n) = entries.next() {
            if n > self.0 {
                return Err(format!("{n} is too big"));
            }
            total += n;
        }
        Ok(total)
    }
}

fn read<V: Visit>(reader: &mut Reader, visitor: V) -> Result<u32, String> {
    let answer = visitor.visit(Access { reader: &mut *reader });
    reader.at += 1;
    answer
}

fn first<A: Entries>(mut entries: A) -> Option<u32> {
    entries.next()
}

fn forward<A: Entries>(label: u32, entries: A) -> u32 {
    label + first(entries).unwrap_or(0)
}

fn read_made<V: Visit>(reader: &mut Reader, visitor: V) -> Result<u32, String> {
    let total = visitor.visit(Access::new(reader))?;
    reader.at += 10;
    Ok(total)
}

fn main() {
    let mut reader = Reader { at: 0 };
    let got = from(Key { reader: &mut reader });
    println!("{:?} {}", got, reader.at);
    println!("{} {}", forward(100, Access::new(&mut reader)), reader.at);
    let access = Access { reader: &mut reader };
    let got = first(access);
    println!("{:?} {}", got, reader.at);
    println!("{:?} {}", read_made(&mut reader, Sum(100)), reader.at);
    println!("{:?} {}", read_made(&mut reader, Sum(0)), reader.at);
    println!("{:?} {}", read(&mut reader, Sum(100)), reader.at);
    println!("{:?} {}", read(&mut reader, Sum(5)), reader.at);
    println!("{:?} {}", read(&mut reader, Sum(100)), reader.at);
}
