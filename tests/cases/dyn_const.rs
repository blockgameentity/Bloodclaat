// Only copies of `Suite` implement `Seal`, one for each length, and a static turns them into the
// enum before the copies are made.
trait Seal: Send + Sync {
    fn seal(&self) -> usize;
    fn told(&self);
}

struct Suite<const K: usize>;

impl<const K: usize> Seal for Suite<K> {
    fn seal(&self) -> usize {
        K + 1
    }

    fn told(&self) {
        println!("suite of {K}");
    }
}

static ALL: &[&dyn Seal] = &[&Suite::<16>, &Suite::<32>];

struct Config {
    suite: &'static dyn Seal,
}

fn main() {
    for s in ALL {
        println!("{}", s.seal());
        s.told();
    }
    let c = Config { suite: &Suite::<32> };
    println!("{}", c.suite.seal());
    c.suite.told();
}
