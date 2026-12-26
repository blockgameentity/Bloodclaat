//! A walk through a trie that keeps frames of views on a stack, names kept from a generic
//! `AsRef<str>`, and answers copied out of values with drop work, as regex-automata's thompson compiler.
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
struct Step {
    byte: u8,
    next: usize,
}

#[derive(Clone, Default)]
struct State {
    steps: Vec<Step>,
    chunks: Vec<(usize, usize)>,
}

impl State {
    fn active_start(&self) -> usize {
        self.chunks.last().map_or(0, |&(_, end)| end)
    }

    fn active(&self) -> &[Step] {
        let start = self.active_start();
        &self.steps[start..]
    }

    fn chunks(&self) -> Chunks<'_> {
        Chunks { steps: &*self.steps, chunks: self.chunks.iter(), active: Some(self.active()) }
    }

    fn add_match(&mut self) {
        let start = self.active_start();
        self.chunks.push((start, self.steps.len()));
    }
}

#[derive(Debug)]
struct Chunks<'a> {
    steps: &'a [Step],
    chunks: std::slice::Iter<'a, (usize, usize)>,
    active: Option<&'a [Step]>,
}

impl<'a> Iterator for Chunks<'a> {
    type Item = &'a [Step];

    fn next(&mut self) -> Option<&'a [Step]> {
        if let Some(&(start, end)) = self.chunks.next() {
            return Some(&self.steps[start..end]);
        }
        if let Some(chunk) = self.active.take() {
            return Some(chunk);
        }
        None
    }
}

struct Frame<'a> {
    chunks: Chunks<'a>,
    steps: std::slice::Iter<'a, Step>,
    union: Vec<usize>,
    sparse: Vec<Step>,
}

impl<'a> Frame<'a> {
    fn new(state: &'a State) -> Frame<'a> {
        let mut chunks = state.chunks();
        let chunk = chunks.next().unwrap();
        let steps = chunk.iter();
        Frame { chunks, steps, union: vec![], sparse: vec![] }
    }
}

struct Trie {
    states: Vec<State>,
}

impl Trie {
    fn add(&mut self, word: &[u8]) {
        let mut at = 0;
        for &byte in word {
            let active = self.states[at].active();
            at = match active.binary_search_by_key(&byte, |t| t.byte) {
                Ok(i) => active[i].next,
                Err(i) => {
                    let next = self.states.len();
                    self.states.push(State::default());
                    let i = self.states[at].active_start() + i;
                    self.states[at].steps.insert(i, Step { byte, next });
                    next
                }
            };
        }
        self.states[at].add_match();
    }

    fn compile(&self, out: &mut Vec<String>) -> Result<usize, String> {
        let end = out.len();
        out.push("end".to_string());
        let mut stack = vec![];
        let mut f = Frame::new(&self.states[0]);
        loop {
            if let Some(t) = f.steps.next() {
                if self.states[t.next].steps.is_empty() {
                    f.sparse.push(Step { byte: t.byte, next: end });
                } else {
                    f.sparse.push(Step { byte: t.byte, next: 0 });
                    stack.push(f);
                    f = Frame::new(&self.states[t.next]);
                }
                continue;
            }
            if !f.sparse.is_empty() {
                let id = out.len();
                if f.sparse.len() == 1 {
                    let one = f.sparse.pop().unwrap();
                    out.push(format!("range {} {}", one.byte as char, one.next));
                } else {
                    let sparse = std::mem::replace(&mut f.sparse, vec![]);
                    out.push(format!("sparse {sparse:?}"));
                }
                f.union.push(id);
            }
            if let Some(chunk) = f.chunks.next() {
                f.union.push(end);
                f.steps = chunk.iter();
                continue;
            }
            let start = out.len();
            out.push(format!("union {:?}", f.union));
            match stack.pop() {
                None => return Ok(start),
                Some(mut parent) => {
                    let _: &Frame = &parent;
                    parent.sparse.last_mut().unwrap().next = start;
                    f = parent;
                }
            }
        }
    }
}

#[derive(Default, Debug)]
struct Names {
    index: Vec<HashMap<Arc<str>, usize>>,
    names: Vec<Vec<Option<Arc<str>>>>,
}

impl Names {
    fn add<N: AsRef<str>>(&mut self, pid: usize, group: usize, maybe: Option<N>) -> Result<(), String> {
        if let Some(name) = maybe {
            let name = Arc::<str>::from(name.as_ref());
            if self.index[pid].contains_key(&*name) {
                return Err(format!("twice {name}"));
            }
            self.index[pid].insert(Arc::clone(&name), group);
            self.names[pid].push(Some(name));
        } else {
            self.names[pid].push(None);
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
enum Kind {
    Group(Box<Hir>),
    Word(String),
}

#[derive(Clone, Debug)]
struct Hir {
    kind: Kind,
}

impl Drop for Hir {
    fn drop(&mut self) {
        if let Kind::Word(w) = &mut self.kind {
            w.clear();
        }
    }
}

impl Hir {
    fn kind(&self) -> &Kind {
        &self.kind
    }
}

fn uncapture(mut hir: &Hir) -> &Hir {
    while let Kind::Group(sub) = hir.kind() {
        hir = sub;
    }
    hir
}

#[derive(Clone, Debug)]
enum Fault {
    Syntax { at: usize, err: Box<Inner> },
    Large(usize),
}

#[derive(Clone, Debug)]
struct Inner {
    text: String,
    more: Option<Kind>,
}

impl Fault {
    fn syntax(&self) -> Option<&Inner> {
        match *self {
            Fault::Syntax { ref err, .. } => Some(err),
            _ => None,
        }
    }
}

trait Find: std::fmt::Debug {
    fn find(&self, s: &str) -> Option<usize>;
}

#[derive(Debug)]
struct One(char);

impl Find for One {
    fn find(&self, s: &str) -> Option<usize> {
        s.find(self.0)
    }
}

#[derive(Debug)]
struct Two(char, char);

impl Find for Two {
    fn find(&self, s: &str) -> Option<usize> {
        s.find(|c| c == self.0 || c == self.1)
    }
}

#[derive(Clone, Debug)]
struct Pre {
    find: Arc<dyn Find>,
    fast: bool,
}

#[derive(Clone, Debug, Default)]
struct Config {
    pre: Option<Option<Pre>>,
}

impl Config {
    fn get_pre(&self) -> Option<&Pre> {
        self.pre.as_ref().unwrap_or(&None).as_ref()
    }
}

fn main() {
    let mut trie = Trie { states: vec![State::default()] };
    for w in ["abc", "ab", "abd", "x", "abda"] {
        trie.add(w.as_bytes());
    }
    let mut out = vec![];
    println!("{:?}", trie.compile(&mut out));
    println!("{out:#?}");
    let mut names = Names { index: vec![HashMap::new()], names: vec![vec![]] };
    println!("{:?}", names.add::<&str>(0, 0, None));
    println!("{:?} {:?}", names.add(0, 1, Some("year")), names.add(0, 2, Some("year")));
    let own = String::from("day");
    println!("{:?} {:?}", names.add(0, 2, Some(own.as_str())), names.names);
    let word = Hir { kind: Kind::Word("w".into()) };
    let hir = Hir { kind: Kind::Group(Box::new(Hir { kind: Kind::Group(Box::new(word)) })) };
    println!("{:?} {:?}", uncapture(&hir), hir);
    let f = Fault::Syntax { at: 3, err: Box::new(Inner { text: "bad".into(), more: None }) };
    let g = Fault::Large(2);
    println!("{:?} {:?}", f.syntax().map(|e| e.text.len()), g.syntax().is_none());
    if let Fault::Syntax { at, err } = &f {
        println!("{at} {:?}", err.more);
    }
    let c = Config { pre: Some(Some(Pre { find: Arc::new(One('l')), fast: true })) };
    let d = Config { pre: Some(Some(Pre { find: Arc::new(Two('o', 'h')), fast: false })) };
    for c in [&c, &d, &Config::default()] {
        println!("{:?}", c.get_pre().map(|p| (p.fast, p.find.find("hello"))));
    }
}
