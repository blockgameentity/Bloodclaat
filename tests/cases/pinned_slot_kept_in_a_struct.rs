// A struct that keeps a `Pin<&mut Option<T>>` and clears it through that.
use std::pin::Pin;

struct Guard<'a, T>(Pin<&'a mut Option<T>>, bool);

impl<'a, T> Guard<'a, T> {
    fn new(slot: Pin<&'a mut Option<T>>) -> Self {
        Guard(slot, false)
    }
    fn mark(&mut self) {
        self.1 = true;
    }
    fn end(&mut self) {
        if self.1 {
            self.0.set(None);
        }
    }
}

fn main() {
    let mut slot = Some("body".to_string());
    {
        let mut g = Guard::new(Pin::new(&mut slot));
        g.end();
    }
    println!("{slot:?}");
    {
        let mut g = Guard::new(Pin::new(&mut slot));
        g.mark();
        g.end();
    }
    println!("{slot:?}");
}
