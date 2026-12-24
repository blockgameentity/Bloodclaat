// A trait with one implementer that holds a borrow, and others that give a field of self away,
// change one, or only read.
trait End {
    fn end(self) -> Result<String, ()>;
}
struct Seq<'a> {
    held: &'a [u8],
}
struct Owned {
    name: String,
}
struct Counted {
    count: u32,
}
struct Read {
    size: u32,
}
impl<'a> End for Seq<'a> {
    fn end(self) -> Result<String, ()> {
        Ok(self.held.len().to_string())
    }
}
impl End for Owned {
    fn end(self) -> Result<String, ()> {
        Ok(self.name)
    }
}
impl End for Counted {
    fn end(mut self) -> Result<String, ()> {
        self.count += 1;
        Ok(self.count.to_string())
    }
}
impl End for Read {
    fn end(self) -> Result<String, ()> {
        Ok(self.size.to_string())
    }
}
fn end<T: End>(t: T) -> String {
    t.end().unwrap_or_default()
}
fn main() {
    let owned = Owned { name: "kept".to_string() };
    println!("{}", end(owned));
    println!("{} {}", end(Counted { count: 1 }), end(Read { size: 3 }));
}
