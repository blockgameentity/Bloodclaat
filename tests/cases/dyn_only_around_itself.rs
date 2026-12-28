// A `dyn` whose only type holds the `dyn` again, so no value of it is ever made, with methods that take `&mut self`: the
// connection of an HTTP client built without a connector.
trait Conn {
    fn read(&mut self, into: &mut Vec<u8>) -> usize;
    fn close(&mut self);
    fn name(&self) -> String;
}

struct Counted {
    inner: Box<dyn Conn>,
    reads: u32,
}

impl Conn for Counted {
    fn read(&mut self, into: &mut Vec<u8>) -> usize {
        self.reads += 1;
        self.inner.read(into)
    }
    fn close(&mut self) {
        self.inner.close()
    }
    fn name(&self) -> String {
        format!("counted {}", self.inner.name())
    }
}

fn wrap(c: Option<Box<dyn Conn>>) -> Option<Box<dyn Conn>> {
    match c {
        Some(inner) => Some(Box::new(Counted { inner, reads: 0 })),
        None => None,
    }
}

fn main() {
    let mut into = vec![1];
    match wrap(None) {
        Some(mut c) => {
            println!("{} {}", c.name(), c.read(&mut into));
            c.close();
        }
        None => println!("no connection {into:?}"),
    }
}
