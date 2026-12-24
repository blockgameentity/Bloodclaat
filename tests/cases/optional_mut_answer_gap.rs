//@ gap: a `&mut` that a function picks, used other than by
struct C { n: u32 }
fn num(c: &mut C) -> Option<&mut u32> { Some(&mut c.n) }
fn bump() {
    let mut c = C { n: 0 };
    let mut u = num(&mut c);
    if let Some(x) = u.as_mut() { **x += 1; }
    println!("{}", c.n);
}

fn main() {
    bump();
}
