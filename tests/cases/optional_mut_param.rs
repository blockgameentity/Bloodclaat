struct C {
    n: u32,
}

struct Kept {
    s: String,
    v: Vec<u32>,
}

fn name(why: Option<&mut String>) {
    if let Some(w) = why {
        w.push('!');
    }
}
fn name2(mut why: Option<&mut String>) {
    if let Some(w) = why.as_mut() {
        w.push('?');
    }
    name(why.as_deref_mut());
    name(why);
}
fn list(why: Option<&mut Vec<u32>>) {
    match why {
        Some(w) => w.push(1),
        None => {}
    }
}
fn num(why: Option<&mut u32>) {
    if let Some(w) = why {
        *w += 1;
    }
}
fn st(why: Option<&mut C>) {
    let Some(w) = why else { return };
    w.n += 1;
}
fn bump(k: &mut u32) {
    *k += 10;
}
fn on(mut k: Option<&mut u32>, times: u32) -> u32 {
    if times == 0 {
        return 0;
    }
    if k.is_none() {
        return 1;
    }
    if let Some(k) = k.as_deref_mut() {
        bump(k);
    }
    on(k.as_deref_mut(), times - 1) + 2
}
fn twice(k: Option<&mut u32>) {
    if let Some(k) = k {
        bump(k);
        bump(k);
    }
}

fn main() {
    let mut kept = Kept {
        s: String::from("a"),
        v: vec![],
    };
    name(Some(&mut kept.s));
    name2(Some(&mut kept.s));
    name2(None);
    list(Some(&mut kept.v));
    list(None);
    let mut ks = [1, 2];
    num(Some(&mut ks[1]));
    let mut c = C { n: 1 };
    st(Some(&mut c));
    twice(Some(&mut ks[0]));
    println!("{} {}", on(Some(&mut ks[0]), 3), on(None, 2));
    println!("{} {:?} {ks:?} {}", kept.s, kept.v, c.n);
}
