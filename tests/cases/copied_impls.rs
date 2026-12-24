// Traits of the program implemented for types that hold themselves: for any argument, with a
// bound, and for one.

trait Count {
    fn count(&self) -> usize;
    fn twice(&self) -> usize {
        self.count() * 2
    }
}

trait Total {
    type Sum;
    fn total(&self) -> Self::Sum;
}

enum List<T> {
    Nil,
    Cons(T, Box<List<T>>),
}

impl<T> Count for List<T> {
    fn count(&self) -> usize {
        match self {
            List::Nil => 0,
            List::Cons(_, next) => 1 + next.count(),
        }
    }
}

impl Total for List<u32> {
    type Sum = u32;
    fn total(&self) -> u32 {
        match self {
            List::Nil => 0,
            List::Cons(n, next) => *n + next.total(),
        }
    }
}

struct Tree<T> {
    value: T,
    under: Vec<Tree<T>>,
}

trait Show {
    fn show(&self) -> String;
}

impl<T: std::fmt::Display> Show for Tree<T> {
    fn show(&self) -> String {
        let mut text = format!("{}", self.value);
        for t in &self.under {
            text.push('(');
            text.push_str(&t.show());
            text.push(')');
        }
        text
    }
}

fn counted<C: Count>(c: &C) -> usize {
    c.twice() + c.count()
}

fn main() {
    let numbers = List::Cons(3u32, Box::new(List::Cons(4, Box::new(List::Nil))));
    let words = List::Cons("a", Box::new(List::Nil));
    println!("{} {} {}", numbers.count(), counted(&words), numbers.total());
    let tree = Tree { value: 1u32, under: vec![Tree { value: 2, under: Vec::new() }] };
    let named = Tree { value: "x".to_string(), under: Vec::new() };
    println!("{} {}", tree.show(), named.show());
}
