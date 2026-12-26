//! What each of a list lends, given on to a function that takes any iterator of what borrows it.
use std::borrow::Borrow;

#[derive(Clone, Debug, PartialEq)]
struct Properties(Box<Inner>);

#[derive(Clone, Debug, PartialEq)]
struct Inner { least: Option<usize>, utf8: bool }

#[derive(Clone, Debug)]
struct Hir { kind: Kind, props: Properties }

#[derive(Clone, Debug)]
enum Kind { Empty, Class(String), Group(Box<Hir>), Repeat(usize, Box<Hir>) }

impl Hir {
    fn properties(&self) -> &Properties { &self.props }
    fn kind(&self) -> &Kind { &self.kind }
    fn new(kind: Kind, least: usize) -> Hir { Hir { kind, props: Properties(Box::new(Inner { least: Some(least), utf8: least != 3 })) } }
}

impl Properties {
    fn union<I, P>(props: I) -> Properties
    where
        I: IntoIterator<Item = P>,
        P: Borrow<Properties>,
    {
        let mut it = props.into_iter().peekable();
        let mut all = Inner { least: None, utf8: true };
        if it.peek().is_none() { all.utf8 = false; }
        for prop in it {
            let p = prop.borrow();
            all.utf8 = all.utf8 && p.0.utf8;
            all.least = match (all.least, p.0.least) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
        }
        Properties(Box::new(all))
    }
    fn alternation(alts: &[Hir]) -> Properties {
        Properties::union(alts.iter().map(|hir| hir.properties()))
    }
}

fn uncapture(mut hir: &Hir) -> &Hir {
    while let Kind::Group(sub) = hir.kind() { hir = sub; }
    hir
}

fn required(hir: &Hir) -> Option<&String> {
    let hir = uncapture(hir);
    match hir.kind() {
        Kind::Class(cls) => Some(cls),
        Kind::Repeat(n, sub) if *n > 0 => match uncapture(sub).kind() { Kind::Class(cls) => Some(cls), _ => None },
        _ => None,
    }
}

fn main() {
    let a = Hir::new(Kind::Class("az".to_string()), 2);
    let g = Hir::new(Kind::Group(Box::new(a.clone())), 5);
    let r = Hir::new(Kind::Repeat(1, Box::new(g.clone())), 3);
    let e = Hir::new(Kind::Empty, 0);
    let all = [a, g, r, e];
    println!("{:?}", Properties::alternation(&all));
    println!("{:?}", Properties::alternation(&all[..2]));
    println!("{:?}", Properties::alternation(&[]));
    for h in &all { println!("{:?} {:?}", required(h), h.properties() == all[0].properties()); }
}
