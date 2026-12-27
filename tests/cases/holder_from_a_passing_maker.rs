// A function that answers the holder another function makes over what it was lent, twice over, without a Drop.
pub struct Out<'a> { to: &'a mut String, sep: char, n: usize }
impl<'a> Out<'a> {
    fn new(sep: char, to: &'a mut String) -> Self { Out { to, sep, n: 0 } }
    fn put(&mut self, s: &str) { if self.n > 0 { self.to.push(self.sep); } self.to.push_str(s); self.n += 1; }
}
struct Style { sep: char }
impl Style {
    fn out<'a>(&self, to: &'a mut String) -> Out<'a> { Out::new(self.sep, to) }
    fn started<'a>(&self, to: &'a mut String, first: &str) -> Out<'a> { let mut o = self.out(to); o.put(first); o }
}
fn commas(to: &mut String) -> Out<'_> { open(to, ',') }
fn open(to: &mut String, sep: char) -> Out<'_> { Out::new(sep, to) }
fn main() {
    let mut s = String::from("[");
    { let mut o = commas(&mut s); o.put("a"); o.put("b"); }
    s.push('|');
    { let mut o = Style { sep: ';' }.out(&mut s); o.put("c"); o.put("d"); }
    s.push('|');
    { let mut o = Style { sep: '-' }.started(&mut s, "e"); o.put("f"); println!("{}", o.n); }
    s.push(']');
    println!("{s}");
}
