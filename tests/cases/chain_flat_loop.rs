struct Site { outputs: Vec<(u32, u32)>, body: Vec<Body> }
struct Body { candidates: Vec<(u32, u32)> }
fn value_at(p: &[u32], b: usize, r: u32) -> Option<u32> {
    let mut i = b;
    while i < p.len() {
        if p[i] == r { return Some(r + i as u32); }
        i += 1;
    }
    None
}
fn check(site: &Site, p: &[u32], x: usize, c: Option<usize>) -> String {
    let outputs = site.outputs.iter().map(|o| ("output", o, value_at(p, x, o.0)));
    let candidates = site.body.iter().zip(c).flat_map(|(body, c)| {
        body.candidates.iter().map(move |o| ("candidate", o, value_at(p, c, o.0)))
    });
    let mut wrong = Vec::new();
    for (kind, &(reg, meaning), value) in outputs.chain(candidates) {
        let held = value.map_or(0, |v| v * 2);
        if held != meaning {
            wrong.push(format!("{kind} v{reg} is listed as {meaning:?} and holds {held}"));
        }
    }
    wrong.join("; ")
}
fn first_big(rows: &[Vec<u32>], extra: &[u32]) -> Option<u32> {
    let doubled = rows.iter().flat_map(|r| {
        r.iter().map(|x| {
            println!("row {x}");
            x * 2
        })
    });
    for v in extra.iter().copied().chain(doubled) {
        if v % 2 == 1 {
            continue;
        }
        println!("see {v}");
        if v > 5 {
            return Some(v);
        }
    }
    None
}
fn main() {
    println!("{:?}", first_big(&[vec![1, 2], vec![], vec![4]], &[3, 2]));
    println!("{:?}", first_big(&[], &[1]));
    let site = Site { outputs: vec![(1, 2), (2, 9)], body: vec![Body { candidates: vec![(3, 3), (4, 0)] }] };
    println!("{}", check(&site, &[1, 2, 3], 0, Some(1)));
}
