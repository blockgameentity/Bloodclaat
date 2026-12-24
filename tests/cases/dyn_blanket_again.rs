// A block of its own for `Arc<dyn Ac>` of a trait that `Ac` requires, which only hands on, as
// aho-corasick's `Automaton`: the enum's impl of that trait is the one written.
use std::sync::Arc;

mod automaton {
    pub trait Sealed {}
    impl Sealed for crate::Nfa {}

    pub trait Automaton: Sealed {
        fn start(&self) -> u32;
        fn twice(&self) -> u32 {
            self.start() * 2
        }
    }

    impl Automaton for crate::Nfa {
        fn start(&self) -> u32 {
            self.0
        }
    }

    pub fn thrice<A: Automaton>(a: A) -> u32 {
        a.start() * 3
    }
}

use automaton::{thrice, Automaton, Sealed};

trait Ac: Automaton + Send + Sync + 'static {}

impl<A> Ac for A where A: Automaton + Send + Sync + 'static {}

impl Sealed for Arc<dyn Ac> {}

impl Automaton for Arc<dyn Ac> {
    fn start(&self) -> u32 {
        (**self).start()
    }
}

struct Nfa(u32);

struct Searcher {
    aut: Arc<dyn Ac>,
}

fn main() {
    let s = Searcher { aut: Arc::new(Nfa(3)) };
    println!("{} {}", s.aut.start(), s.aut.twice());
    println!("{}", thrice(s.aut.clone()));
}
