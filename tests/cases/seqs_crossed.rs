//! A value moved through a method that is given a `&mut` of one made for it, and lists moved between
//! two `&mut` that one call answers, as regex-syntax's literal extractor.
#[derive(Clone, Debug)]
struct Seq {
    lits: Option<Vec<String>>,
}

impl Seq {
    fn of(s: &str) -> Seq {
        Seq { lits: Some(s.split('|').map(|x| x.to_string()).collect()) }
    }

    fn preamble<'a>(&'a mut self, other: &'a mut Seq) -> Option<(&'a mut Vec<String>, &'a mut Vec<String>)> {
        let two = match other.lits {
            None => {
                self.lits = None;
                return None;
            }
            Some(ref mut l) => l,
        };
        let one = match self.lits {
            None => {
                two.drain(..);
                return None;
            }
            Some(ref mut l) => l,
        };
        Some((one, two))
    }

    fn cross(&mut self, other: &mut Seq) {
        let (one, two) = match self.preamble(other) {
            None => return,
            Some((one, two)) => (one, two),
        };
        let cap = one.len().saturating_mul(two.len());
        for a in std::mem::replace(one, Vec::with_capacity(cap)) {
            for b in two.iter() {
                one.push(format!("{a}{b}"));
            }
        }
        two.drain(..);
    }
}

struct Extractor {
    limit: usize,
}

impl Extractor {
    fn extract(&self, s: &str) -> Seq {
        Seq::of(s)
    }

    fn cross(&self, mut one: Seq, two: &mut Seq) -> Seq {
        one.cross(two);
        if one.lits.as_ref().map_or(0, |l| l.len()) > self.limit {
            one.lits = None;
        }
        one
    }

    fn all(&self, parts: &[&str]) -> Seq {
        let mut seq = Seq::of("");
        for p in parts {
            if seq.lits.is_none() {
                break;
            }
            seq = self.cross(seq, &mut self.extract(p));
        }
        seq
    }

    fn twice(&self, s: &str) -> Seq {
        let sub = self.extract(s);
        let mut seq = sub.clone();
        for _ in 0..2 {
            seq = self.cross(seq, &mut sub.clone());
        }
        seq
    }
}

#[derive(Clone, Copy, Debug)]
struct Tr {
    to: u32,
}

#[derive(Debug)]
struct Sparse {
    trs: Box<[Tr]>,
}

enum State {
    Many { trs: Vec<Tr> },
    One(Tr),
}

fn built(states: &[State]) -> Vec<Sparse> {
    let mut out = vec![];
    for s in states.iter() {
        match *s {
            State::Many { ref trs } => {
                let trs = trs.to_vec().into_boxed_slice();
                let sparse = Sparse { trs };
                out.push(sparse);
            }
            State::One(t) => out.push(Sparse { trs: vec![t].into_boxed_slice() }),
        }
    }
    out
}

fn main() {
    let e = Extractor { limit: 6 };
    println!("{:?}", e.all(&["a|b", "c", "d|e"]));
    println!("{:?}", e.all(&["a|b", "c|d", "d|e", "f"]));
    println!("{:?}", e.twice("x"));
    println!("{:?}", e.twice("x|y"));
    let mut a = Seq::of("1|2");
    let mut b = Seq { lits: None };
    a.cross(&mut b);
    println!("{a:?} {b:?}");
    b = Seq::of("3|4");
    a.cross(&mut b);
    println!("{a:?} {b:?}");
    println!("{:?}", built(&[State::One(Tr { to: 1 }), State::Many { trs: vec![Tr { to: 2 }, Tr { to: 3 }] }]));
}
