// The first of a filtered chain over a list, lent out of the list, as tracing-subscriber's
// `SpanStack::current`.
#[derive(Debug, Clone, PartialEq)]
struct Id(u64);

struct Entry {
    id: Id,
    duplicate: bool,
}

struct Stack {
    stack: Vec<Entry>,
}

impl Stack {
    fn iter(&self) -> impl Iterator<Item = &Id> {
        self.stack
            .iter()
            .rev()
            .filter_map(|Entry { id, duplicate }| if !*duplicate { Some(id) } else { None })
    }

    fn current(&self) -> Option<&Id> {
        self.iter().next()
    }
}

fn main() {
    let mut s = Stack { stack: Vec::new() };
    println!("{:?}", s.current());
    s.stack.push(Entry { id: Id(1), duplicate: false });
    s.stack.push(Entry { id: Id(2), duplicate: false });
    s.stack.push(Entry { id: Id(1), duplicate: true });
    println!("{:?}", s.current());
    for id in s.iter() {
        println!("{}", id.0);
    }
}
