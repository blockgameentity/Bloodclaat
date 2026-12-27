// A generic function given a `&mut` of a `&mut` of a `&mut`: the copy for it changes the one value they all lead to.
trait Sink {
    fn take(&mut self, n: String);
    fn count(&self) -> usize;
}

impl<T: Sink + ?Sized> Sink for &mut T {
    fn take(&mut self, n: String) {
        (**self).take(n)
    }
    fn count(&self) -> usize {
        (**self).count()
    }
}

#[derive(Default, Debug)]
struct Kept {
    notes: Vec<String>,
}

impl Sink for Kept {
    fn take(&mut self, n: String) {
        self.notes.push(n);
    }
    fn count(&self) -> usize {
        self.notes.len()
    }
}

#[derive(Default, Debug)]
struct Counted {
    seen: usize,
}

impl Sink for Counted {
    fn take(&mut self, n: String) {
        self.seen += n.len();
    }
    fn count(&self) -> usize {
        self.seen
    }
}

fn feed<T: Sink>(mut to: T, name: &str) -> usize {
    to.take(name.to_string());
    to.take(format!("{name}{name}"));
    to.count()
}

fn thrice<T: Sink>(mut to: T) -> usize {
    feed(&mut to, "a") * 100 + feed(&mut &mut to, "b") * 10 + feed(&mut &mut &mut to, "c")
}

fn main() {
    let mut kept = Kept::default();
    println!("{}", thrice(&mut kept));
    println!("{} {:?}", feed(&mut &mut kept, "d"), kept);
    let mut counted = Counted::default();
    println!("{}", thrice(&mut counted));
    println!("{:?}", counted);
}
