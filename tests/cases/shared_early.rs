//! Early returns while borrowed, handles in lists and maps, and the counts and drop order they give.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
type H = Rc<RefCell<Vec<Loud>>>;
fn add(h: &H, n: &'static str, stop: bool) -> Option<usize> {
    let mut g = h.borrow_mut();
    if stop { return None; }
    g.push(Loud(n));
    let len = g.len();
    if len > 2 { return Some(len); }
    drop(g);
    Some(h.borrow().len() * 10)
}
struct Node { all: Vec<H>, by: HashMap<u32, H> }
pub fn run() -> String {
    let h: H = Rc::new(RefCell::new(vec![]));
    let mut out = format!("{:?} {:?} {:?}\n", add(&h, "a", false), add(&h, "b", true), add(&h, "c", false));
    out += &format!("{:?}\n", add(&h, "d", false));
    let mut n = Node { all: vec![h.clone(), h.clone()], by: HashMap::new() };
    n.by.insert(1, h.clone());
    let old = n.by.insert(1, Rc::new(RefCell::new(vec![Loud("m")])));
    out += &format!("{} {}\n", Rc::strong_count(&h), old.is_some());
    drop(old);
    n.all.pop();
    out += &format!("{}\n", Rc::strong_count(&h));
    for x in n.all.iter() { let gone = x.borrow_mut().pop(); drop(gone); }
    let len = h.borrow().len();
    out += &format!("{len}\n");
    let moved = h;
    let list = std::mem::take(&mut *moved.borrow_mut());
    println!("taken {}", list.len());
    drop(n);
    println!("end");
    out
}
