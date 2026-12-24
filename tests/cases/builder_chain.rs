//! Methods that change `self` and answer it, chained on a local and on a value made on the spot.

pub struct B {
    a: u32,
    names: Vec<String>,
}

impl B {
    fn new() -> B { B { a: 0, names: Vec::new() } }
    fn a(&mut self, v: u32) -> &mut B { self.a = v; self }
    fn name(&mut self, v: &str) -> &mut Self {
        if !v.is_empty() {
            self.names.push(v.to_string());
        }
        self
    }
    fn bump(&mut self) -> &mut B {
        if self.a > 100 {
            return self;
        }
        self.a += 1;
        self
    }
    fn show(&self) -> String { format!("{} {}", self.a, self.names.join(",")) }
}

pub fn run() -> String {
    let mut b = B::new();
    b.a(1).name("x").name("y");
    let one = b.show();
    let two = B::new().a(2).name("z").show();
    let mut c = B::new();
    c.a(3);
    c.name("w").a(4);
    let three = B::new().bump().bump().name("q").show();
    c.bump().name("");
    format!("{one};{two};{three};{}", c.show())
}
