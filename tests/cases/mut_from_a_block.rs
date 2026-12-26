//! `let out = unsafe { &mut *guard }`: the local names what the block does, so that writes land there.
use std::sync::Mutex;

struct Held {
    names: Vec<String>,
    count: u32,
}

fn plain(m: &Mutex<Vec<i32>>) {
    let mut g = m.lock().unwrap();
    let out = &mut *g;
    out.push(1);
}

fn block(m: &Mutex<Vec<i32>>) {
    let mut g = m.lock().unwrap();
    let out = { &mut *g };
    out.push(2);
    out[0] = 7;
}

#[allow(unused_unsafe)]
fn text(m: &Mutex<String>) {
    let mut g = m.lock().unwrap();
    let out = unsafe { &mut *(&mut *g) };
    out.push_str("x");
}

fn parts(h: &mut Held) {
    let names = { &mut h.names };
    names.push("new".to_string());
    let count = { { &mut h.count } };
    *count += 5;
    // A copy is what the block makes here.
    let apart = &mut { h.count };
    *apart += 100;
    println!("{apart}");
}

fn main() {
    let m = Mutex::new(vec![0]);
    plain(&m);
    block(&m);
    let s = Mutex::new(String::new());
    text(&s);
    println!("{:?} {:?}", m.lock().unwrap(), s.lock().unwrap());
    let mut h = Held { names: vec![], count: 1 };
    parts(&mut h);
    println!("{:?} {}", h.names, h.count);
    let mut rows = [[1, 2], [3, 4]];
    let at = 1;
    let row = { &mut rows[at] };
    row[0] = 9;
    println!("{rows:?}");
}
