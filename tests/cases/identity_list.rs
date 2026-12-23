// Statics that are their address: compared, kept in a list through `AtomicPtr`, and found again.

use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

trait Listed: Sync {
    fn title(&self) -> &str;

    fn is_node(&self) -> bool {
        true
    }
}

struct Node {
    hits: AtomicUsize,
    name: &'static str,
    next: AtomicPtr<Node>,
}

impl Node {
    const fn new(name: &'static str) -> Node {
        Node { hits: AtomicUsize::new(0), name, next: AtomicPtr::new(ptr::null_mut()) }
    }
}

impl Listed for Node {
    fn title(&self) -> &str {
        self.name
    }
}

struct Id(&'static dyn Listed);

struct List {
    head: AtomicPtr<Node>,
    len: AtomicUsize,
}

static LIST: List = List { head: AtomicPtr::new(ptr::null_mut()), len: AtomicUsize::new(0) };
static A: Node = Node::new("a");
static B: Node = Node::new("b");

fn push(list: &List, node: &'static Node) {
    let mut head = list.head.load(Ordering::Acquire);
    loop {
        node.next.store(head, Ordering::Release);
        assert_ne!(node as *const _, head);
        match list.head.compare_exchange(head, node as *const _ as *mut _, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => break,
            Err(current) => head = current,
        }
    }
    list.len.fetch_add(1, Ordering::Relaxed);
}

fn walk(list: &List) -> String {
    let mut out = String::new();
    let mut head = list.head.load(Ordering::Acquire);
    while let Some(node) = unsafe { head.as_ref() } {
        out += &format!("{}:{} ", node.name, node.hits.fetch_add(1, Ordering::Relaxed));
        head = node.next.load(Ordering::Acquire);
    }
    out
}

fn register(listed: &'static dyn Listed) {
    if listed.is_node() {
        let node = unsafe { &*(listed as *const dyn Listed as *const Node) };
        push(&LIST, node);
    }
}

fn same(a: &Id, b: &Id) -> bool {
    ptr::eq(a.0 as *const _ as *const (), b.0 as *const _ as *const ())
}

pub fn run() -> String {
    let mut out = String::new();
    out += &format!("[{}]\n", walk(&LIST));
    push(&LIST, &A);
    register(&B);
    out += &format!("{}\n", walk(&LIST));
    out += &format!("{}\n", walk(&LIST));
    out += &format!("{} {}\n", A.hits.load(Ordering::Relaxed), LIST.len.load(Ordering::Relaxed));
    let (x, y, z) = (Id(&A), Id(&A), Id(&B));
    out += &format!("{} {} {}\n", same(&x, &y), same(&x, &z), z.0.title());
    out += &format!("{} {}\n", ptr::eq(&A, &A), ptr::eq(&A, &B));
    out
}
