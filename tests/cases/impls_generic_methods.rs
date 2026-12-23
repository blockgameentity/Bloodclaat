//! Generic methods of a trait on tuples, arrays and the unit type, which have no `Type.method`.
trait Show {
    fn show<W: Sink>(&self, to: &mut W);

    fn twice<W: Sink>(&self, to: &mut W) {
        self.show(to);
        self.show(to);
    }
}

trait Sink {
    fn put(&mut self, v: u32);
}

struct Sum(u32);

impl Sink for Sum {
    fn put(&mut self, v: u32) {
        self.0 = self.0 * 10 + v;
    }
}

impl Show for (u32, u32) {
    fn show<W: Sink>(&self, to: &mut W) {
        to.put(self.0);
        to.put(self.1);
    }
}

impl Show for (u32, u32, u32) {
    fn show<W: Sink>(&self, to: &mut W) {
        to.put(self.2);
    }
}

impl Show for [u32; 2] {
    fn show<W: Sink>(&self, to: &mut W) {
        to.put(self[1]);
    }
}

impl Show for () {
    fn show<W: Sink>(&self, to: &mut W) {
        to.put(9);
    }
}

impl Show for str {
    fn show<W: Sink>(&self, to: &mut W) {
        to.put(self.len() as u32);
    }
}

fn main() {
    let mut s = Sum(0);
    (1u32, 2u32).show(&mut s);
    (3u32, 4u32, 5u32).show(&mut s);
    [6u32, 7u32].twice(&mut s);
    ().show(&mut s);
    "ab".show(&mut s);
    println!("{}", s.0);
}
