pub trait Visitor {
    fn see(&mut self, x: u64);
}

pub trait Visit {
    fn visit<V: Visitor>(&self, v: &mut V);
}

pub struct Count(pub u64);

impl Visitor for Count {
    fn see(&mut self, x: u64) {
        self.0 += x;
    }
}

pub trait Chain: Sized {
    fn total(&self) -> u64;
    fn set(&mut self, total: u64);

    /// A generic default method that only a copy can say.
    fn push<T: Visit>(mut self, next: &T) -> Self {
        let mut c = Count(self.total());
        next.visit(&mut c);
        self.set(c.0);
        self
    }
}

pub struct Root(pub u64);
pub struct Other(pub u64);

impl Chain for Root {
    fn total(&self) -> u64 {
        self.0
    }
    fn set(&mut self, total: u64) {
        self.0 = total;
    }
}

impl Chain for Other {
    fn total(&self) -> u64 {
        self.0
    }
    fn set(&mut self, total: u64) {
        self.0 = total * 2;
    }
}
