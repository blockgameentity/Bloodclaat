//! `{:?}` of an `Option<&VecDeque<T>>` that a method answers.
use std::collections::{HashMap, VecDeque};

struct Queues {
    by_name: HashMap<String, VecDeque<u32>>,
    last: VecDeque<String>,
}

impl Queues {
    fn named(&self, name: &str) -> Option<&VecDeque<u32>> {
        self.by_name.get(name)
    }
    fn last(&self) -> Option<&VecDeque<String>> {
        (!self.last.is_empty()).then_some(&self.last)
    }
}

pub fn run() -> String {
    let mut q = Queues {
        by_name: HashMap::new(),
        last: VecDeque::new(),
    };
    q.by_name.insert("a".into(), VecDeque::from([2, 3]));
    q.by_name.get_mut("a").unwrap().push_front(1);
    let before = format!("{:?} {:?} {:?}", q.named("a"), q.named("b"), q.last());
    q.last.push_back("x\"y".into());
    format!("{before}\n{:?} {:#?}", q.last(), q.named("a"))
}
