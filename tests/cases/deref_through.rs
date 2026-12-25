use std::ops::Deref;

struct Larger {
    left: u32,
    right: u32,
}

impl Deref for Larger {
    type Target = u32;
    fn deref(&self) -> &u32 {
        if self.left > self.right { &self.left } else { &self.right }
    }
}

struct Named {
    number: u32,
}

impl Deref for Named {
    type Target = u32;
    fn deref(&self) -> &u32 {
        &self.number
    }
}

struct Outer {
    named: Named,
}

impl Deref for Outer {
    type Target = u32;
    fn deref(&self) -> &u32 {
        self.named.deref()
    }
}

struct Wrapped {
    inner: Larger,
}

impl Deref for Wrapped {
    type Target = u32;
    fn deref(&self) -> &u32 {
        self.inner.deref()
    }
}

fn main() {
    for (left, right) in [(3, 9), (12, 4)] {
        let w = Wrapped { inner: Larger { left, right } };
        let n: u32 = *w;
        println!("{n} {}", *w + 1);
        let o = Outer { named: Named { number: left * right } };
        let m: u32 = *o;
        println!("{m}");
    }
}
