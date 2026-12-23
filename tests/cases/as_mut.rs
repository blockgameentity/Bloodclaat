struct P { last: Option<(u32, u32)>, per: Vec<Option<u32>> }
fn tick(p: &mut P, x: u32) {
    if let Some(t) = &mut p.last { t.0 += x; t.1 += 1; }
    if let Some(r) = &mut p.per[0] { *r += x; }
    if let Some(t) = p.last.as_mut() { t.0 += 2; }
    if let Some(r) = p.per[0].as_mut() { *r += 2; }
    match p.last.as_mut() {
        Some(t) => t.1 += 7,
        None => p.per.push(None),
    }
    let Some(h) = &mut p.last else { return };
    h.1 += 100;
    let Some(g) = p.per[0].as_mut() else { return };
    *g += 1000;
}
pub fn run() -> String {
    let mut p = P { last: Some((1, 2)), per: vec![Some(3)] };
    tick(&mut p, 5);
    let first = format!("{:?} {:?}", p.last, p.per);
    p.last = None;
    tick(&mut p, 1);
    format!("{first} {:?} {:?}", p.last, p.per)
}
