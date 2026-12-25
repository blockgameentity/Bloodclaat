//! A `Drop` that only unnests a tree, with closures, `vec!` and `extend` of a `drain`, does
//! nothing that can be seen: what holds one is matched and popped as plain data.

use std::cell::RefCell;

enum Tree {
    Leaf(u32),
    One(Box<Node>),
    Many(Vec<Tree>),
    Set(Box<Set>),
}

struct Node {
    sub: Tree,
    name: String,
}

enum Set {
    Item(Item),
    Pair(Box<Set>, Box<Set>),
}

enum Item {
    Empty(u32),
    Union(Vec<Item>),
    Nested(Box<Set>),
}

impl Tree {
    fn flat(&self) -> bool {
        matches!(self, Tree::Leaf(_))
    }
}

impl Set {
    fn is_bare(&self) -> bool {
        matches!(self, Set::Item(Item::Empty(_)))
    }

    fn empty() -> Set {
        Set::Item(Item::Empty(0))
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        use core::mem;

        match *self {
            Tree::Leaf(_) | Tree::Set(_) => return,
            Tree::One(ref x) if x.sub.flat() => return,
            Tree::Many(ref x) if x.is_empty() => return,
            _ => {}
        }

        let zero = || 0;
        let empty = || Tree::Leaf(zero());
        let mut stack = vec![mem::replace(self, empty())];
        while let Some(mut tree) = stack.pop() {
            match tree {
                Tree::Leaf(_) | Tree::Set(_) => {}
                Tree::One(ref mut x) => {
                    stack.push(mem::replace(&mut x.sub, empty()));
                }
                Tree::Many(ref mut x) => {
                    stack.extend(x.drain(..));
                }
            }
        }
    }
}

impl Drop for Set {
    fn drop(&mut self) {
        use core::mem;

        match *self {
            Set::Item(ref item) => match *item {
                Item::Empty(_) => return,
                Item::Union(ref x) if x.is_empty() => return,
                Item::Nested(ref x) if x.is_bare() => return,
                _ => {}
            },
            Set::Pair(ref a, ref b) if a.is_bare() && b.is_bare() => return,
            Set::Pair(..) => {}
        }

        let zero = || 0;
        let empty_set = || Set::Item(Item::Empty(zero()));
        let mut stack = vec![mem::replace(self, empty_set())];
        while let Some(mut set) = stack.pop() {
            match set {
                Set::Item(ref mut item) => match *item {
                    Item::Empty(_) => {}
                    Item::Union(ref mut items) => {
                        stack.extend(items.drain(..).map(Set::Item));
                    }
                    Item::Nested(ref mut x) => {
                        stack.push(mem::replace(x, empty_set()));
                    }
                },
                Set::Pair(ref mut a, ref mut b) => {
                    stack.push(mem::replace(a, empty_set()));
                    stack.push(mem::replace(b, empty_set()));
                }
            }
        }
    }
}

enum State {
    Group { concat: Vec<Tree>, group: Tree, flag: bool },
    Alternation(Tree),
    Class(Set),
}

struct Parser {
    stack: RefCell<Vec<State>>,
}

impl Parser {
    fn pop_end(&self, concat: Tree) -> Result<Tree, String> {
        let mut stack = self.stack.borrow_mut();
        let ast = match stack.pop() {
            None => Ok(concat),
            Some(State::Alternation(alt)) => Ok(Tree::Many(vec![alt, concat])),
            Some(State::Group { group, .. }) => {
                return Err(format!("unclosed {}", size(&group)));
            }
            Some(State::Class(set)) => {
                return Err(format!("class {}", weigh(&set)));
            }
        };
        match stack.pop() {
            None => ast,
            Some(State::Alternation(_)) => unreachable!(),
            Some(State::Class(set)) => Err(format!("class {}", weigh(&set))),
            Some(State::Group { group, .. }) => Err(format!("still {}", size(&group))),
        }
    }
}

fn size(t: &Tree) -> u32 {
    match t {
        Tree::Leaf(n) => *n,
        Tree::One(x) => 1 + size(&x.sub) + x.name.len() as u32,
        Tree::Many(x) => x.iter().map(size).sum(),
        Tree::Set(s) => weigh(s),
    }
}

fn weigh(s: &Set) -> u32 {
    match s {
        Set::Item(Item::Empty(n)) => *n,
        Set::Item(Item::Union(x)) => x.len() as u32,
        Set::Item(Item::Nested(x)) => weigh(x),
        Set::Pair(a, b) => weigh(a) + weigh(b),
    }
}

fn tree(n: u32) -> Tree {
    let mut t = Tree::Leaf(n);
    for _ in 0..3 {
        t = Tree::Many(vec![Tree::One(Box::new(Node { sub: t, name: "n".to_string() })), Tree::Leaf(n)]);
    }
    t
}

fn end(states: Vec<State>) {
    let p = Parser { stack: RefCell::new(states) };
    match p.pop_end(tree(1)) {
        Ok(v) => println!("ok {}", size(&v)),
        Err(e) => println!("err {e}"),
    }
    println!("left {}", p.stack.borrow().len());
}

fn main() {
    let mut deep = Tree::Leaf(1);
    for _ in 0..100_000 {
        deep = Tree::One(Box::new(Node { sub: deep, name: String::new() }));
    }
    println!("deep {}", deep.flat());
    drop(deep);
    let group = || State::Group { concat: vec![tree(2)], group: tree(3), flag: true };
    let class = || State::Class(Set::Pair(Box::new(Set::empty()), Box::new(Set::Item(Item::Union(vec![Item::Empty(1)])))));
    end(vec![]);
    end(vec![State::Alternation(tree(4))]);
    end(vec![group()]);
    end(vec![group(), State::Alternation(tree(5))]);
    end(vec![class()]);
    end(vec![class(), State::Alternation(Tree::Set(Box::new(Set::empty())))]);
}
