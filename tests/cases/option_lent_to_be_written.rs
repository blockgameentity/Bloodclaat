//@ gap: a list of what an iterator lends to be written
//! An `Option` of a `&mut` held as an iterator: what is written through it has to reach the field.
use std::option;
struct Field<T>(Option<T>);
impl<T> Field<T> {
    fn as_mut(&mut self) -> Option<&mut T> { self.0.as_mut() }
    fn mut_iter(&mut self) -> option::IntoIter<&mut T> { self.as_mut().into_iter() }
}
fn main() {
    let mut f = Field(Some(3u32));
    for v in f.mut_iter() { *v += 1; }
    println!("{:?}", f.0);
}
