//! `dedup_by` whose closure changes the two it compares, on a list in a borrowed `Option`.
#[derive(Clone, Debug, PartialEq)]
struct Literal {
    bytes: Vec<u8>,
    exact: bool,
}

impl Literal {
    fn new(s: &str, exact: bool) -> Literal {
        Literal { bytes: s.as_bytes().to_vec(), exact }
    }
    fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    fn is_exact(&self) -> bool {
        self.exact
    }
    fn make_inexact(&mut self) {
        self.exact = false;
    }
}

#[derive(Debug)]
struct Seq {
    literals: Option<Vec<Literal>>,
}

impl Seq {
    fn dedup(&mut self) {
        if let Some(ref mut lits) = self.literals {
            lits.dedup_by(|lit1, lit2| {
                if lit1.as_bytes() != lit2.as_bytes() {
                    return false;
                }
                if lit1.is_exact() != lit2.is_exact() {
                    lit1.make_inexact();
                    lit2.make_inexact();
                }
                true
            });
        }
    }
}

fn main() {
    let l = |s, e| Literal::new(s, e);
    for lits in [
        None,
        Some(vec![]),
        Some(vec![l("a", true)]),
        Some(vec![l("a", true), l("a", false), l("a", true), l("b", true), l("b", true), l("a", true)]),
        Some(vec![l("a", false), l("b", true), l("b", false), l("c", false), l("c", false)]),
    ] {
        let mut s = Seq { literals: lits };
        s.dedup();
        println!("{s:?}");
    }
    // The first of the two is the later one, and a change to the one that stays is seen by the next.
    let mut sums = vec![1, 1, 2, 5, 9, 9, 18];
    sums.dedup_by(|later, kept| {
        let same = *later == *kept;
        if same {
            *kept += *later;
        }
        same
    });
    println!("{sums:?}");
}
