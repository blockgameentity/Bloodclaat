//! A struct of two `&mut` out of `RefCell` guards, worked on in a loop or in a closure, in either branch.
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Debug, Default)]
struct Builder {
    states: Vec<Vec<(u8, u8, usize)>>,
    limit: usize,
}

impl Builder {
    fn add_empty(&mut self) -> Result<usize, String> {
        self.add(vec![])
    }
    fn add(&mut self, t: Vec<(u8, u8, usize)>) -> Result<usize, String> {
        if self.states.len() >= self.limit {
            return Err(format!("more than {} states", self.limit));
        }
        self.states.push(t);
        Ok(self.states.len() - 1)
    }
}

#[derive(Debug, Default)]
struct State {
    compiled: HashMap<Vec<(u8, u8, usize)>, usize>,
    uncompiled: Vec<Node>,
}

#[derive(Debug)]
struct Node {
    trans: Vec<(u8, u8, usize)>,
    last: Option<(u8, u8)>,
}

struct Compiler<'a> {
    builder: &'a mut Builder,
    state: &'a mut State,
    target: usize,
}

impl State {
    fn clear(&mut self) {
        self.compiled.clear();
        self.uncompiled.clear();
    }
}

impl<'a> Compiler<'a> {
    fn new(builder: &'a mut Builder, state: &'a mut State) -> Result<Compiler<'a>, String> {
        let target = builder.add_empty()?;
        state.clear();
        let mut c = Compiler { builder, state, target };
        c.add_empty();
        Ok(c)
    }
    fn add_empty(&mut self) {
        self.state.uncompiled.push(Node { trans: vec![], last: None });
    }
    fn finish(&mut self) -> Result<(usize, usize), String> {
        self.compile_from(0)?;
        let node = self.state.uncompiled.pop().expect("a root").trans;
        let start = self.compile(node)?;
        Ok((start, self.target))
    }
    fn add(&mut self, ranges: &[(u8, u8)]) -> Result<(), String> {
        let prefix = ranges
            .iter()
            .zip(&self.state.uncompiled)
            .take_while(|&(range, node)| node.last.as_ref().map_or(false, |t| (t.0, t.1) == (range.0, range.1)))
            .count();
        assert!(prefix < ranges.len());
        self.compile_from(prefix)?;
        let last = self.state.uncompiled.len().checked_sub(1).expect("nodes");
        self.state.uncompiled[last].last = Some(ranges[prefix]);
        for r in &ranges[prefix + 1..] {
            self.state.uncompiled.push(Node { trans: vec![], last: Some(*r) });
        }
        self.add_empty();
        Ok(())
    }
    fn compile_from(&mut self, from: usize) -> Result<(), String> {
        let mut next = self.target;
        while from + 1 < self.state.uncompiled.len() {
            let mut node = self.state.uncompiled.pop().unwrap();
            node.freeze(next);
            next = self.compile(node.trans)?;
        }
        let last = self.state.uncompiled.len() - 1;
        self.state.uncompiled[last].freeze(next);
        Ok(())
    }
    fn compile(&mut self, node: Vec<(u8, u8, usize)>) -> Result<usize, String> {
        if let Some(id) = self.state.compiled.get(&node) {
            return Ok(*id);
        }
        let id = self.builder.add(node.clone())?;
        self.state.compiled.insert(node, id);
        Ok(id)
    }
}

impl Node {
    fn freeze(&mut self, next: usize) {
        if let Some(last) = self.last.take() {
            self.trans.push((last.0, last.1, next));
        }
    }
}

struct Words {
    list: Vec<Vec<(u8, u8)>>,
}

impl Words {
    fn iter<E, F: FnMut(&[(u8, u8)]) -> Result<(), E>>(&self, mut f: F) -> Result<(), E> {
        for w in &self.list {
            f(w)?;
        }
        Ok(())
    }
}

struct Outer {
    builder: RefCell<Builder>,
    state: RefCell<State>,
    words: RefCell<Words>,
}

impl Outer {
    fn class(&self, stored: bool, words: &[&[(u8, u8)]]) -> Result<(usize, usize), String> {
        if stored {
            let mut kept = self.words.borrow_mut();
            kept.list.clear();
            for w in words {
                kept.list.push(w.to_vec());
            }
            let mut builder = self.builder.borrow_mut();
            let mut state = self.state.borrow_mut();
            let mut c = Compiler::new(&mut *builder, &mut *state)?;
            kept.iter(|seq| -> Result<(), String> {
                c.add(&seq)?;
                Ok(())
            })?;
            c.finish()
        } else {
            let mut builder = self.builder.borrow_mut();
            let mut state = self.state.borrow_mut();
            let mut c = Compiler::new(&mut *builder, &mut *state)?;
            for w in words {
                c.add(w)?;
            }
            c.finish()
        }
    }
}

fn main() {
    let words: [&[(u8, u8)]; 3] = [&[(1, 2), (5, 6)], &[(1, 2), (7, 8)], &[(3, 4), (5, 6)]];
    for limit in [0, 1, 3, 20] {
        let o = Outer {
            builder: RefCell::new(Builder { states: vec![], limit }),
            state: RefCell::new(State::default()),
            words: RefCell::new(Words { list: vec![] }),
        };
        for stored in [false, true] {
            println!("{:?}", o.class(stored, &words));
            println!("{:?} {}", o.builder.borrow().states, o.state.borrow().uncompiled.len());
        }
    }
}
