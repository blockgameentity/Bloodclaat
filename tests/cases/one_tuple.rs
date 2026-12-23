trait Size {
    fn size(&self) -> u32;
}

impl Size for (u32,) {
    fn size(&self) -> u32 {
        self.0 + 1
    }
}

impl Size for u32 {
    fn size(&self) -> u32 {
        *self
    }
}

fn wrap(n: u32) -> (u32,) {
    (n,)
}

fn main() {
    let one: (u32,) = wrap(4);
    let (inner,) = one;
    let all: Vec<(u32,)> = vec![one, (inner + 1,)];
    for &(v,) in &all {
        println!("{v} {}", (v,).size() + v.size());
    }
}
