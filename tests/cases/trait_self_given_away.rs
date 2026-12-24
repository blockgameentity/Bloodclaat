// A trait with one implementer that holds a borrow and one that gives a field of self away.
trait End {
    fn end(self) -> String;
}
struct Seq<'a> {
    held: &'a [u8],
}
struct Owned {
    name: String,
}
impl<'a> End for Seq<'a> {
    fn end(self) -> String {
        self.held.len().to_string()
    }
}
impl End for Owned {
    fn end(self) -> String {
        self.name
    }
}
fn end<T: End>(t: T) -> String {
    t.end()
}
fn main() {
    let owned = Owned { name: "kept".to_string() };
    println!("{}", end(owned));
}
