//@ gap: one `&mut` that a function picks used among the statements written for each place of another
struct Item {
    n: u64,
}

struct Store {
    a: Item,
    b: Item,
}

impl Store {
    fn pick(&mut self, k: usize) -> &mut Item {
        if k == 0 { &mut self.a } else { &mut self.b }
    }
}

fn main() {
    let mut s = Store { a: Item { n: 1 }, b: Item { n: 2 } };
    let mut t = Store { a: Item { n: 3 }, b: Item { n: 4 } };
    let x = s.pick(0);
    let y = t.pick(1);
    x.n += y.n;
    y.n += x.n;
    println!("{} {} {} {}", s.a.n, s.b.n, t.a.n, t.b.n);
}
