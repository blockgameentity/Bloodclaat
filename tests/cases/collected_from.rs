use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

pub fn run() -> String {
    let v = 7usize;
    let mut q = VecDeque::from([0usize, v]);
    q.push_back(3);
    let first = q.pop_front();
    let mut inside: HashSet<usize> = HashSet::from([v]);
    inside.insert(v);
    let sorted = BTreeSet::from([9u32, 2, 9]);
    let known = HashMap::from([(1u32, 2u32), (3, 4), (1, 5)]);
    let ranks = BTreeMap::from([(2u32, "b".to_string()), (1, "a".to_string())]);
    let mut names = Vec::new();
    for (k, n) in &ranks { names.push(format!("{k}{n}")); }
    let turned: BTreeSet<u32> = [sorted.len() as u32].into();
    format!("{:?} {} {} {} {} {} {} {}", first, q.len(), inside.len(), sorted.contains(&2), known[&1] + known[&3], known.len(), names.join(","), turned.contains(&2))
}
