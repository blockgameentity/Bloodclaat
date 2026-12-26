use std::borrow::Borrow;

struct Limits {
    most: u32,
}

struct Counter<P> {
    p: P,
    depth: u32,
}

impl<P: Borrow<Limits>> Counter<P> {
    fn deeper(&mut self) -> Result<(), u32> {
        let limit = self.p.borrow().most;
        if self.depth >= limit {
            return Err(limit);
        }
        self.depth += 1;
        Ok(())
    }
}

trait Visit {
    fn start(&mut self) {}
    fn pre(&mut self) -> Result<(), u32>;
    fn post(&mut self) {}
    fn inside(&mut self) {}
    fn between(&mut self) {}
    fn after(&mut self) {}
    fn finish(&mut self) {}
}

impl<P: Borrow<Limits>> Visit for Counter<P> {
    fn start(&mut self) {
        self.depth = 0;
    }
    fn pre(&mut self) -> Result<(), u32> {
        self.deeper()
    }
    fn post(&mut self) {
        self.depth -= 1;
    }
    fn inside(&mut self) {}
    fn between(&mut self) {}
    fn after(&mut self) {}
    fn finish(&mut self) {
        println!("finished at {}", self.depth);
    }
}

fn walk<V: Visit>(v: &mut V, levels: u32) -> Result<(), u32> {
    v.start();
    for _ in 0..levels {
        v.pre()?;
    }
    v.post();
    v.finish();
    Ok(())
}

fn main() {
    let limits = Limits { most: 3 };
    let held: &Limits = &limits;
    for levels in [1, 3, 4] {
        let mut counter = Counter { p: held, depth: 0 };
        println!("{:?}", walk(&mut counter, levels));
    }
}
