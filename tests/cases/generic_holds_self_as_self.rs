// Generic types that name themselves as `Self` in their fields, with derived traits.

#[derive(Clone, Debug, PartialEq)]
enum Pattern<F> {
    Var,
    Idx(Vec<(F, Self)>),
}

#[derive(Debug)]
struct Tree<V> {
    held: V,
    under: Vec<Self>,
}

fn count(p: &Pattern<u32>) -> usize {
    match p {
        Pattern::Var => 1,
        Pattern::Idx(all) => all.iter().map(|(_, p)| count(p)).sum(),
    }
}

pub fn run() -> String {
    let p: Pattern<u32> = Pattern::Idx(vec![(1, Pattern::Var), (2, Pattern::Idx(vec![(3, Pattern::Var)]))]);
    let q = p.clone();
    let t = Tree { held: 1u8, under: vec![Tree { held: 2u8, under: Vec::new() }] };
    format!("{} {} {p:?} {t:?}", count(&p), p == q)
}
