// Derived and written std traits on types that hold themselves.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Default)]
struct Tree<T> {
    value: T,
    under: Vec<Tree<T>>,
}

enum List<T> {
    Nil,
    Cons(T, Box<List<T>>),
}

impl<T: fmt::Display> fmt::Display for List<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            List::Nil => f.write_str("."),
            List::Cons(x, rest) => write!(f, "{x} {rest}"),
        }
    }
}

struct Chain<T> {
    name: T,
    next: Option<Box<Chain<T>>>,
}

impl<T> Drop for Chain<T> {
    fn drop(&mut self) {
        println!("gone");
    }
}

// Equality, a clone and a default that are not what a derive would write.
struct Ring<T> {
    value: T,
    seen: u32,
    next: Option<Box<Ring<T>>>,
}

impl<T: PartialEq> PartialEq for Ring<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}


impl<T: Default> Default for Ring<T> {
    fn default() -> Self {
        Ring { value: T::default(), seen: 100, next: None }
    }
}

fn main() {
    let tree = Tree { value: 1u32, under: vec![Tree { value: 2, under: Vec::new() }] };
    let same = tree.clone();
    println!("{:?} {}", same, same == tree);
    let empty: Tree<String> = Tree::default();
    println!("{empty:?} {}", Tree { value: "x".to_string(), under: Vec::new() } == empty);
    let words = List::Cons("a", Box::new(List::Cons("b", Box::new(List::Nil))));
    println!("{words}");
    let ring = Ring { value: 7u32, seen: 0, next: Some(Box::new(Ring { value: 8, seen: 5, next: None })) };
    let again = Ring { value: 7u32, seen: 9, next: None };
    println!("{} {} {}", ring == again, again.seen, again.next.as_ref().map_or(0, |r| r.seen));
    let other: Ring<u32> = Ring::default();
    println!("{} {} {}", other == ring, other.seen, other.next.is_none());
    let chain = Chain { name: 1u8, next: Some(Box::new(Chain { name: 2, next: None })) };
    println!("{} {}", chain.name, chain.next.is_some());
}
