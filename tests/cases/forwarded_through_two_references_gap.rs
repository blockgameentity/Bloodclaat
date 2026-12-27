// A trait with an impl for `&mut T` that hands on to `T`, called where `T` is a `&mut` itself, with values that end:
// whether the call ends what it is given asks which impl it goes to, which asked the same of that impl's own body.
//@ gap: call on a type parameter of a trait method that needs effects
struct Note(String);

impl Drop for Note {
    fn drop(&mut self) {
        println!("end {}", self.0);
    }
}

trait Sink {
    fn take(&mut self, n: Note);
    fn count(&self) -> usize;
    fn take_two(&mut self, a: Note, b: Note) {
        self.take(a);
        self.take(b);
    }
}

impl<T: Sink + ?Sized> Sink for &mut T {
    fn take(&mut self, n: Note) {
        (**self).take(n)
    }
    fn count(&self) -> usize {
        (**self).count()
    }
}

#[derive(Default)]
struct Kept {
    notes: Vec<Note>,
}

impl Sink for Kept {
    fn take(&mut self, n: Note) {
        println!("take {}", n.0);
        self.notes.push(n);
    }
    fn count(&self) -> usize {
        self.notes.len()
    }
}

#[derive(Default)]
struct Counted {
    seen: usize,
}

impl Sink for Counted {
    fn take(&mut self, n: Note) {
        self.seen += n.0.len();
    }
    fn count(&self) -> usize {
        self.seen
    }
}

fn feed<T: Sink>(mut to: T, name: &str) -> usize {
    to.take(Note(name.to_string()));
    to.take_two(Note(format!("{name}1")), Note(format!("{name}2")));
    to.count()
}

fn twice<T: Sink>(mut to: T) -> usize {
    feed(&mut to, "a") + feed(&mut &mut to, "b")
}

fn main() {
    let mut kept = Kept::default();
    println!("{}", twice(&mut kept));
    println!("{}", feed(&mut kept, "c"));
    let mut counted = Counted::default();
    println!("{}", twice(&mut counted));
    println!("{} {}", kept.count(), counted.count());
}
