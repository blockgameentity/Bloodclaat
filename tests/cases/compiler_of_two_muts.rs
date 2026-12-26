//! A struct of two `&mut` parameters made by a function that can fail, worked on and finished.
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

fn run(builder: &mut Builder, state: &mut State, words: &[&[(u8, u8)]]) -> Result<(usize, usize), String> {
    let mut c = Compiler::new(&mut *builder, &mut *state)?;
    for w in words {
        c.add(w)?;
    }
    c.finish()
}

fn main() {
    let mut state = State::default();
    for limit in [0, 1, 3, 20] {
        let mut b = Builder { states: vec![], limit };
        let words: [&[(u8, u8)]; 3] = [&[(1, 2), (5, 6)], &[(1, 2), (7, 8)], &[(3, 4), (5, 6)]];
        println!("{:?}", run(&mut b, &mut state, &words));
        println!("{:?} {}", b.states, state.uncompiled.len());
    }
}
