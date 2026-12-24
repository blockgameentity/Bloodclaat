// A self taken by value stays movable wherever an implementer gives a field of it away, changes it
// or writes through it, one that holds a view included.
trait End {
    fn end(self) -> Result<String, ()>;
}
trait Close {
    fn close(self) -> String;
}
trait Tally {
    fn tally(self);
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
struct Named<'a> {
    held: &'a [u8],
    name: String,
}
struct Into<'a> {
    held: &'a [u8],
    into: &'a mut u32,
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
impl<'a> Close for Named<'a> {
    fn close(self) -> String {
        self.name
    }
}
impl<'a> Tally for Into<'a> {
    fn tally(self) {
        *self.into += self.held.len() as u32;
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
