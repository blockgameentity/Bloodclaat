//! A list of shared, changeable nodes walked with `while let`, which moves each handle on and counts it once.
use std::cell::RefCell;
use std::rc::Rc;

type Link = Option<Rc<RefCell<Node>>>;

struct Node { value: u32, next: Link }

struct List { head: Link, len: u32 }

impl List {
    fn push(&mut self, value: u32) {
        let old = self.head.take();
        self.head = Some(Rc::new(RefCell::new(Node { value, next: old })));
        self.len += 1;
    }

    fn sum(&self) -> u32 {
        let mut total = 0;
        let mut cur = self.head.clone();
        while let Some(n) = cur {
            total += n.borrow().value;
            cur = n.borrow().next.clone();
        }
        total
    }

    fn bump_all(&self) {
        let mut cur = self.head.clone();
        while let Some(n) = cur {
            n.borrow_mut().value += 1;
            cur = n.borrow().next.clone();
        }
    }

    fn pop(&mut self) -> Option<u32> {
        let head = self.head.take()?;
        self.head = head.borrow().next.clone();
        self.len -= 1;
        let v = head.borrow().value;
        Some(v)
    }

    fn head_count(&self) -> usize {
        match &self.head {
            Some(h) => Rc::strong_count(h),
            None => 0,
        }
    }
}

pub fn run() -> String {
    let mut list = List { head: None, len: 0 };
    for i in 1..6 {
        list.push(i);
    }
    let a = list.sum();
    list.bump_all();
    let b = list.sum();
    let c = list.head_count();
    let extra = list.head.clone();
    let d = list.head_count();
    drop(extra);
    let p = list.pop();
    format!("{a} {b} {c} {d} {p:?} {} {} {}", list.sum(), list.len, list.head_count())
}
