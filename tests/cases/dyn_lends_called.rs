//@ gap: main: counter on a dyn, which lends what may change
// The enum hands back copies, so what a method lends through a `dyn` to be changed is not reached.
trait Counts {
    fn counter(&mut self) -> &mut u32;
}

struct Tally(u32);

impl Counts for Tally {
    fn counter(&mut self) -> &mut u32 {
        &mut self.0
    }
}

fn main() {
    let mut c: Box<dyn Counts> = Box::new(Tally(1));
    *c.counter() += 1;
    println!("{}", c.counter());
}
