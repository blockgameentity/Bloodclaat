//@ gap: an `Option<&mut>` parameter or answer written through or handed on
struct C {
    n: u32,
}

trait Put {
    fn put(&self, k: Option<&mut u32>);
}
impl Put for C {
    fn put(&self, k: Option<&mut u32>) {
        if let Some(k) = k {
            *k = self.n;
        }
    }
}

fn set(o: &mut Option<&mut u32>) {
    if let Some(x) = o {
        **x += 1;
    }
}
fn unwrapped(o: Option<&mut u32>) {
    *o.unwrap() += 1;
}

fn bump() {
    let mut n = 1;
    set(&mut Some(&mut n));
    unwrapped(Some(&mut n));
    C { n: 7 }.put(Some(&mut n));
    println!("{n}");
}

fn main() {
    bump();
}
