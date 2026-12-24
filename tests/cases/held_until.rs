//! A `&mut` local that is done with before the block names the owner again: a copy has to be stored
//! back right after its last use.
struct Open {
    n: u32,
}

struct S {
    open: Option<Open>,
    seen: u32,
}

impl S {
    fn total(&self) -> u32 {
        self.seen + self.open.as_ref().map_or(0, |o| o.n)
    }

    fn tick(&mut self, by: u32) -> u32 {
        let o = self.open.as_mut().expect("open");
        o.n += by;
        o.n *= 2;
        [1, 1].iter().for_each(|k| o.n += k);
        self.seen += 1;
        self.total()
    }
}

fn main() {
    let mut s = S { open: Some(Open { n: 1 }), seen: 0 };
    println!("{}", s.tick(2));
    println!("{}", s.tick(3));
    println!("{}", s.total());
}
