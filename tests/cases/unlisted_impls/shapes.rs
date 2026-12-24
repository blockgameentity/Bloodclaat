pub trait Describe {
    type Out;
    const SEP: char = ',';
    fn describe(&self) -> Self::Out;
}

pub trait Visitor {
    type Value;
    const STEP: u32 = 1;
    fn visit(self, n: u32) -> Self::Value;
}

pub struct Pair {
    pub a: u32,
    pub b: u32,
}

pub fn walk<V: Visitor>(v: V) -> V::Value {
    v.visit(7)
}

pub fn show<D: Describe<Out = String>>(d: &D) -> String {
    d.describe()
}
