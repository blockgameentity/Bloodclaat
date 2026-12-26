#[derive(Clone, Copy)]
struct Id(u32);

impl Id {
    fn as_usize(&self) -> usize {
        self.0 as usize
    }
}

impl<T> std::ops::Index<Id> for Vec<T> {
    type Output = T;

    fn index(&self, index: Id) -> &T {
        &self[index.as_usize()]
    }
}

impl<T> std::ops::IndexMut<Id> for Vec<T> {
    fn index_mut(&mut self, index: Id) -> &mut T {
        &mut self[index.as_usize()]
    }
}

struct Trans {
    byte: u8,
    next: u32,
}

struct Sparse {
    all: Vec<u32>,
}

enum State {
    Empty { next: u32 },
    Range { trans: Trans },
    Union { all: Vec<u32> },
    Sparse(Sparse),
    Fail,
}

struct Builder {
    states: Vec<State>,
    grown: usize,
}

impl Builder {
    fn patch(&mut self, from: Id, to: u32) -> usize {
        let before = self.grown;
        match self.states[from] {
            State::Empty { ref mut next } => {
                *next = to;
            }
            State::Range { ref mut trans } => {
                trans.next = to;
            }
            State::Union { ref mut all } => {
                all.push(to);
                self.grown += 1;
            }
            State::Sparse(Sparse { .. }) => panic!("sparse"),
            State::Fail => {}
        }
        self.grown - before
    }

    /// The name bound is the name of the index.
    fn add(&mut self, all: usize, by: u32) {
        match self.states[all] {
            State::Union { ref mut all } => all[0] += by,
            _ => {}
        }
    }
}

impl State {
    fn remap(&mut self, to: &[u32]) {
        match *self {
            State::Empty { ref mut next } => *next = to[*next as usize],
            State::Range { ref mut trans } => trans.next = to[trans.next as usize],
            State::Union { ref mut all } => {
                for id in all.iter_mut() {
                    *id = to[*id as usize];
                }
            }
            State::Sparse(Sparse { ref mut all }) => {
                for id in all.iter_mut() {
                    *id = to[*id as usize];
                }
                all.push(9);
            }
            State::Fail => {}
        }
    }

    fn show(&self) -> String {
        match self {
            State::Empty { next } => format!("empty {next}"),
            State::Range { trans } => format!("{} {}", trans.byte, trans.next),
            State::Union { all } => format!("union {all:?}"),
            State::Sparse(s) => format!("sparse {:?}", s.all),
            State::Fail => "fail".to_string(),
        }
    }
}

fn main() {
    let mut b = Builder {
        states: vec![
            State::Empty { next: 0 },
            State::Range { trans: Trans { byte: 7, next: 0 } },
            State::Union { all: vec![1] },
            State::Sparse(Sparse { all: vec![2, 0] }),
            State::Fail,
        ],
        grown: 0,
    };
    println!("{} {} {}", b.patch(Id(0), 1), b.patch(Id(1), 2), b.patch(Id(2), 0));
    println!("{}", b.patch(Id(4), 0));
    b.add(2, 1);
    for s in b.states.iter_mut() {
        s.remap(&[4, 5, 6]);
        println!("{}", s.show());
    }
}
