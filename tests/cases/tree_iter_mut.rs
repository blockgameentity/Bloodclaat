use std::collections::{BTreeMap, BTreeSet};

struct Lane {
    seen: u32,
    marks: Vec<u32>,
}

fn main() {
    let mut lanes: BTreeMap<u32, Lane> = BTreeMap::new();
    for k in [3, 1, 2] {
        lanes.insert(k, Lane { seen: k, marks: Vec::new() });
    }
    for lane in lanes.values_mut() {
        lane.seen *= 10;
        if lane.seen > 20 {
            continue;
        }
        lane.marks.push(lane.seen);
    }
    for (&n, lane) in lanes.iter_mut() {
        if n == 3 {
            break;
        }
        lane.marks.push(n);
    }
    let mut sets: BTreeMap<u8, BTreeSet<u8>> = BTreeMap::new();
    sets.entry(1).or_default().insert(5);
    sets.entry(2).or_default().insert(6);
    sets.values_mut().for_each(|s| {
        s.insert(9);
    });
    let mut counts: BTreeMap<u8, u32> = [(1, 2), (2, 3)].into_iter().collect();
    for count in counts.values_mut() {
        *count += 1;
    }
    for (_, count) in &mut counts {
        *count *= 2;
    }
    for (k, lane) in &lanes {
        println!("{k} {} {:?}", lane.seen, lane.marks);
    }
    println!("{sets:?} {counts:?}");
}
