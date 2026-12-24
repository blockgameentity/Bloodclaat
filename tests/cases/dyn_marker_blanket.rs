// A trait that only gathers others, implemented by a blanket for all that have them, as
// aho-corasick's `AcAutomaton`: its enum holds the types that do.
use std::fmt::Debug;
use std::sync::Arc;

pub struct Match<'h> {
    text: &'h str,
}

pub struct Found<A> {
    over: A,
}

trait Automaton {
    fn start(&self) -> u32;
    fn matches(&self, input: &Match<'_>) -> u32;
    fn prefilter(&self) -> Option<&u32> {
        None
    }
    fn found(&self) -> Found<Self>
    where
        Self: Sized + Clone,
    {
        Found { over: self.clone() }
    }
}

trait Ac: Automaton + Debug + Send + Sync + 'static {}

impl<A> Ac for A where A: Automaton + Debug + Send + Sync + 'static {}

#[derive(Clone, Debug)]
struct Nfa(u32);

#[derive(Clone, Debug)]
struct Dfa;

impl Automaton for Nfa {
    fn start(&self) -> u32 {
        self.0
    }
    fn matches(&self, input: &Match<'_>) -> u32 {
        input.text.len() as u32 + self.0
    }
}

impl Automaton for Dfa {
    fn start(&self) -> u32 {
        100
    }
    fn matches(&self, input: &Match<'_>) -> u32 {
        input.text.len() as u32 * 100
    }
    fn prefilter(&self) -> Option<&u32> {
        Some(&7)
    }
}

#[derive(Clone)]
struct Searcher {
    aut: Arc<dyn Ac>,
}

fn build(dfa: bool) -> Searcher {
    let aut: Arc<dyn Ac> = if dfa { Arc::new(Dfa) } else { Arc::new(Nfa(3)) };
    Searcher { aut }
}

fn main() {
    for dfa in [false, true] {
        let s = build(dfa).clone();
        let m = Match { text: "abcd" };
        println!("{} {}", s.aut.start(), s.aut.matches(&m));
        println!("{:?} {:?}", s.aut.prefilter(), s.aut);
    }
    println!("{}", Nfa(9).found().over.0);
}
