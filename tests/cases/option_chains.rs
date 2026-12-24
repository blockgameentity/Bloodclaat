#[derive(Debug, Default)]
struct P {
    n: u64,
    tags: Vec<String>,
}

struct S {
    held: Option<P>,
    list: Vec<Option<P>>,
    used: u64,
    deep: Option<Box<D>>,
}

struct D {
    stage: Option<P>,
}

fn q(s: &mut S) -> Option<u64> {
    let p = s.held.as_mut()?;
    p.n += 1;
    s.used += p.n;
    Some(p.n)
}

fn tuple(t: &mut Option<(u64, u64)>) -> Option<u64> {
    let (chunk, used) = t.as_mut()?;
    let base = *used;
    *used += 3;
    Some(base + *chunk)
}

fn nested(table: &mut Vec<Option<P>>, i: usize) -> Option<u64> {
    let p = table.get_mut(i)?.as_mut()?;
    p.n += 5;
    Some(p.n)
}

fn filtered(s: &mut S) {
    if let Some(p) = s.held.as_mut().filter(|p| p.n > 0) {
        p.n += 100;
    }
}

fn else_form(s: &mut S) {
    let Some(stage) = s.deep.as_mut().and_then(|d| d.stage.as_mut()) else { return };
    stage.n += 7;
}

fn pair(a: &mut Option<P>, b: &Option<P>) {
    if let (Some(p), Some(n)) = (a.as_mut(), b.as_ref()) {
        p.n += n.n;
    }
}

fn each(v: &mut [Option<P>]) -> u64 {
    let mut runs = 0;
    for w in v.iter_mut() {
        let Some(p) = w.as_mut() else { continue };
        runs += 1;
        p.n += runs;
    }
    runs
}

fn handed(p: Option<&mut P>) {
    if let Some(p) = p {
        p.tags.push("handed".into());
    }
}

fn and_then(list: &mut Vec<Option<P>>) -> u64 {
    let Some(p) = list.get_mut(0).and_then(Option::as_mut) else { return 0 };
    p.n += 1;
    p.n
}

fn main() {
    let mut s = S { held: Some(P::default()), list: vec![None, Some(P::default())], used: 0, deep: Some(Box::new(D { stage: Some(P::default()) })) };
    println!("{:?} {:?}", q(&mut s), q(&mut s));
    let mut t = Some((1, 2));
    println!("{:?} {:?} {t:?}", tuple(&mut t), tuple(&mut t));
    println!("{:?} {:?}", nested(&mut s.list, 0), nested(&mut s.list, 1));
    filtered(&mut s);
    else_form(&mut s);
    let other = Some(P { n: 4, tags: vec![] });
    pair(&mut s.held, &other);
    println!("{}", each(&mut s.list));
    handed(s.held.as_mut());
    println!("{} {}", and_then(&mut s.list), s.used);
    println!("{:?} {:?} {}", s.held, s.list, s.deep.as_ref().unwrap().stage.as_ref().unwrap().n);
}
