//@ gap: an `Option<&mut>` parameter or answer written through or handed on
struct C { n: u32 }

fn name(why: Option<&mut String>) {
    if let Some(w) = why {
        w.push('!');
    }
}
fn name2(mut why: Option<&mut String>) {
    if let Some(w) = why.as_mut() {
        w.push('?');
    }
}
fn list(why: Option<&mut Vec<u32>>) {
    if let Some(w) = why {
        w.push(1);
    }
}
fn num(why: Option<&mut u32>) {
    if let Some(w) = why {
        *w += 1;
    }
}
fn st(why: Option<&mut C>) {
    if let Some(w) = why {
        w.n += 1;
    }
}

fn main() {
    let mut s = String::from("a");
    name(Some(&mut s));
    name2(Some(&mut s));
    let mut v = vec![];
    list(Some(&mut v));
    let mut k = 1;
    num(Some(&mut k));
    let mut c = C { n: 1 };
    st(Some(&mut c));
    println!("{s} {v:?} {k} {}", c.n);
}
