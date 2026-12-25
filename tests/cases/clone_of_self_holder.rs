// A generic struct that holds itself and counted handles, cloned: its handles cannot be counted
// line by line.

//@ gap: cloning a clone_of_self_holder::Node#u8 that holds shared handles

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
struct Node<T> {
    value: Rc<RefCell<T>>,
    under: Vec<Node<T>>,
}

fn copied(node: &Node<u8>) -> usize {
    let again = node.clone();
    again.under.len() + usize::from(*again.value.borrow())
}

pub fn run() -> String {
    let node = Node { value: Rc::new(RefCell::new(7u8)), under: Vec::new() };
    format!("{}", copied(&node))
}
