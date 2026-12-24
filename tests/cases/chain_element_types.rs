// Chains whose element type no side says at once: stored chains, a chain of chains, a flat_map.
use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Cat { Hook(u32), Other }
struct Frame { by: HashMap<(u32, Cat), u64>, hook_calls: HashMap<(u32, u32), u64> }
struct Meta { images: Vec<Option<String>>, memory: Vec<String>, stages: Vec<Vec<String>> }
fn main() {
    let cat = Cat::Hook(7);
    let mut f = Frame { by: HashMap::new(), hook_calls: HashMap::new() };
    f.by.insert((1, cat), 5);
    f.by.insert((3, Cat::Other), 1);
    f.hook_calls.insert((2, 3), 4);
    let ns = f.by.iter().filter_map(|(&(th, cat), &ns)| if let Cat::Hook(fam) = cat { Some((th, fam, ns as f64, 0u64)) } else { None });
    let calls = f.hook_calls.iter().map(|(&(th, fam), &c)| (th, fam, 0.0f64, c));
    for (th, fam, ns, calls) in ns.chain(calls) { println!("{th} {fam} {ns} {calls}"); }
    let m = Meta { images: vec![Some("a".into()), None], memory: vec!["m".into()], stages: vec![vec!["s".into(), "t".into()]] };
    let blobs = m.images.iter().filter_map(|i| i.as_deref())
        .chain(m.memory.iter().map(|x| x.as_str()))
        .chain(m.stages.iter().flat_map(|p| p.iter().map(|s| s.as_str())));
    for blob in blobs { println!("{blob}"); }
    let execs = vec![1u32];
    let entries: Vec<(Vec<bool>, u32)> = vec![(vec![true, false], 5), (vec![false, true], 6)];
    let when: Vec<Vec<u32>> = vec![vec![8], vec![9]];
    let mut live = HashSet::new();
    for n in 0..2usize {
        let kept = entries.iter().filter(|(blocks, _)| blocks[n]).map(|(_, c)| c);
        for c in execs.clone().into_iter().chain(kept.copied()).chain(when[n].clone()) { live.insert(c); print!("{c} "); }
    }
    println!("{}", live.len());
}
