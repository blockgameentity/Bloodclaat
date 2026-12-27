// A second name for an `Option<&mut T>` that is asked and written through in turn, beside the first.
struct Count {
    n: u32,
}

fn add(c: Option<&mut Count>, by: u32) -> bool {
    if let Some(c) = c {
        c.n += by;
        return true;
    }
    false
}

fn twice(mut c: Option<&mut Count>, by: u32) -> u32 {
    let first = c.as_deref_mut();
    let a = add(first, by);
    {
        let c = c.as_deref_mut();
        add(c, by * 10);
    }
    let last = c.as_deref_mut();
    let b = last.is_some();
    if let Some(c) = c {
        c.n += 1;
    }
    a as u32 + b as u32
}

fn main() {
    let mut c = Count { n: 0 };
    println!("{} {}", twice(Some(&mut c), 2), twice(None, 3));
    println!("{}", c.n);
}
