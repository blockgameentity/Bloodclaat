#[derive(Clone, Copy)]
struct Span { a: u64, b: u64 }

fn joined(tokens: &[Span]) -> Option<Span> {
    let mut first = None;
    let mut it = tokens.iter();
    while let Some(t) = it.next() {
        let first = first.get_or_insert(*t);
        if t.b > 5 {
            return Some(Span { a: first.a, b: t.b });
        }
    }
    first
}

fn main() {
    let all = [Span { a: 1, b: 2 }, Span { a: 3, b: 4 }, Span { a: 5, b: 9 }];
    println!("{}", joined(&all).map_or(0, |s| s.a * 100 + s.b));
    println!("{}", joined(&all[1..2]).map_or(0, |s| s.a * 100 + s.b));
    println!("{} {}", filled(None), filled(Some(2)));
}

fn filled(mut n: Option<u64>) -> u64 {
    let v = n.get_or_insert_with(|| 7);
    let a = *v;
    let mut m: Option<u64> = None;
    let d = m.get_or_insert_default();
    a * 10 + *d
}
