use std::sync::{Arc, Mutex};

type H = Arc<Mutex<u32>>;

fn one<T: Clone>(v: &T) -> T {
    v.clone()
}

fn dup<T: Clone>(v: &[T]) -> Vec<T> {
    v.to_vec()
}

fn through<T: Clone>(v: &[T]) -> Vec<T> {
    dup(v)
}

fn mapped<T: Clone>(v: &[T]) -> Vec<T> {
    v.iter().map(Clone::clone).collect()
}

fn replace(to: &mut Vec<H>, from: &Vec<H>) {
    to.clone_from(from);
}

fn main() {
    let h: H = Arc::new(Mutex::new(1));
    let old: H = Arc::new(Mutex::new(9));
    let a = vec![h.clone()];
    let b = through(&a);
    *b[0].lock().unwrap() += 1;
    println!("{} {}", Arc::strong_count(&h), *h.lock().unwrap());
    let c = one(&h);
    println!("{}", Arc::strong_count(&h));
    let d: Vec<H> = a.iter().map(Clone::clone).collect();
    let e: Vec<H> = a.iter().map(Arc::clone).collect();
    let f = mapped(&a);
    println!("{}", Arc::strong_count(&h));
    let mut g = vec![old.clone()];
    replace(&mut g, &a);
    println!("{} {}", Arc::strong_count(&h), Arc::strong_count(&old));
    let mut i: Option<H> = Some(old.clone());
    i.clone_from(&Some(h.clone()));
    println!("{} {}", Arc::strong_count(&h), Arc::strong_count(&old));
    drop(b);
    drop(c);
    drop(d);
    drop(e);
    drop(f);
    drop(g);
    drop(i);
    drop(a);
    *h.lock().unwrap() += 1;
    println!("{} {}", Arc::strong_count(&h), *h.lock().unwrap());
    println!("{} {}", one(&5u32), dup(&[1u32, 2]).len());
}
