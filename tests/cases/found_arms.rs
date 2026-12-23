struct Kind { name: String, hits: u32 }

struct S { kinds: Vec<(u32, u64)>, groups: Vec<(Vec<u32>, u64)>, named: Vec<Kind> }

fn count(s: &mut S, kind: u32) {
    match s.kinds.iter_mut().find(|(k, _)| *k == kind) {
        Some((_, n)) => *n += 1,
        None => s.kinds.push((kind, 1)),
    }
}

fn group(s: &mut S, key: u64, x: u32) {
    if let Some((names, _)) = s.groups.iter_mut().find(|(_, k)| *k == key) {
        names.push(x);
    } else {
        s.groups.push((vec![x], key));
    }
}

fn seen(s: &mut S, kind: u32) -> bool {
    match s.kinds.iter_mut().find(|(k, _)| *k == kind) {
        Some((_, n)) if *n >= 3 => false,
        Some((_, n)) => {
            *n += 1;
            true
        }
        None => true,
    }
}

fn hit(s: &mut S, name: &str) {
    if let Some(k) = s.named.iter_mut().find(|k| k.name == name) {
        k.hits += 1;
        return;
    }
    s.named.push(Kind { name: name.to_string(), hits: 1 });
}

pub fn run() -> String {
    let mut s = S { kinds: Vec::new(), groups: Vec::new(), named: Vec::new() };
    for k in [1, 2, 1, 1, 1] { count(&mut s, k); }
    for (k, x) in [(5, 1), (6, 2), (5, 3)] { group(&mut s, k, x); }
    let a = seen(&mut s, 2);
    let b = seen(&mut s, 1);
    for n in ["a", "b", "a"] { hit(&mut s, n); }
    let names: Vec<String> = s.named.iter().map(|k| format!("{}{}", k.name, k.hits)).collect();
    format!("{:?} {:?} {a} {b} {:?}", s.kinds, s.groups, names)
}
