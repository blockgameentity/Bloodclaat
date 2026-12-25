// A `ref mut` into the variant the last element of a list behind a `RefCell` is, with and without
// drop work in what it holds, left by falling through and by `return`.
use std::cell::RefCell;

struct Named {
    name: String,
}

impl Drop for Named {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

#[derive(Debug)]
struct Branches {
    at: usize,
    asts: Vec<String>,
}

#[derive(Debug)]
enum Frame {
    Group { name: String },
    Branches(Branches),
}

struct Owned {
    at: usize,
    asts: Vec<Named>,
}

enum State {
    Group { name: String },
    Alternation(Owned),
}

struct Parser {
    frames: RefCell<Vec<Frame>>,
    stack: RefCell<Vec<State>>,
}

impl Parser {
    fn plain(&self, at: usize, ast: String) {
        let mut frames = self.frames.borrow_mut();
        if let Some(&mut Frame::Branches(ref mut alts)) = frames.last_mut() {
            alts.asts.push(ast);
            return;
        }
        frames.push(Frame::Branches(Branches { at, asts: vec![ast] }));
    }

    fn early(&self, at: usize, ast: Named) {
        let mut stack = self.stack.borrow_mut();
        if let Some(&mut State::Alternation(ref mut alts)) = stack.last_mut() {
            alts.asts.push(ast);
            return;
        }
        stack.push(State::Alternation(Owned { at, asts: vec![ast] }));
    }

    fn through(&self, at: usize, ast: Named) {
        let mut stack = self.stack.borrow_mut();
        if let Some(&mut State::Alternation(ref mut alts)) = stack.last_mut() {
            alts.asts.push(ast);
        } else {
            stack.push(State::Alternation(Owned { at, asts: vec![ast] }));
        }
    }
}

fn main() {
    let p = Parser {
        frames: RefCell::new(vec![Frame::Group { name: "g".to_string() }]),
        stack: RefCell::new(vec![State::Group { name: "h".to_string() }]),
    };
    for i in 0..3 {
        p.plain(i, format!("a{i}"));
        p.early(i, Named { name: format!("b{i}") });
        p.through(i, Named { name: format!("c{i}") });
    }
    println!("{:?}", p.frames.borrow());
    for s in p.stack.borrow().iter() {
        match s {
            State::Group { name } => println!("group {name}"),
            State::Alternation(a) => println!("alt {} {}", a.at, a.asts.len()),
        }
    }
}
