//! `return` and `?` inside closures that are written into a loop: they leave the closure only.

use std::collections::HashMap;

fn halve(v: u32) -> Option<u32> {
    if v % 2 == 0 { Some(v / 2) } else { None }
}

fn steps(values: &[u32], seen: &mut Vec<u32>) -> String {
    let mapped: Vec<u32> = values
        .iter()
        .map(|&v| {
            if v > 3 {
                return 100;
            }
            v
        })
        .collect();
    let halves: Vec<Option<u32>> = values.iter().map(|&v| Some(halve(v)? + 1)).collect();
    let kept: Vec<u32> = values
        .iter()
        .copied()
        .filter(|&v| {
            if v == 1 {
                return false;
            }
            v < 6
        })
        .collect();
    let found = values.iter().find_map(|&v| {
        seen.push(v);
        let h = halve(v)?;
        if h < 2 {
            return None;
        }
        Some(h)
    });
    let any = values.iter().any(|&v| {
        if v == 0 {
            return false;
        }
        seen.push(10 + v);
        v == 3
    });
    let mut total = 0;
    values.iter().for_each(|&v| {
        if v % 2 == 1 {
            return;
        }
        total += v;
    });
    let folded = values.iter().fold(0, |sum, &v| {
        if v == 2 {
            return sum;
        }
        sum * 10 + v
    });
    let pairs = [(1u32, 2u32), (5, 3), (4, 4)];
    let gaps: Vec<u32> = pairs
        .iter()
        .map(|&(start, end)| {
            if start > end {
                return start - end;
            }
            end - start
        })
        .collect();
    format!("{mapped:?} {halves:?} {kept:?} {found:?} {any} {total} {folded} {gaps:?}")
}

fn in_place() -> String {
    let mut v = vec![5u32, 1, 4, 2, 3];
    v.retain(|&x| {
        if x == 4 {
            return false;
        }
        true
    });
    v.sort_by(|&x, &y| {
        if x > 2 && y > 2 {
            return y.cmp(&x);
        }
        x.cmp(&y)
    });
    let mut made = HashMap::new();
    for key in [1u32, 2, 1] {
        *made.entry(key).or_insert_with(|| {
            if key == 2 {
                return 20;
            }
            10
        }) += 1;
    }
    format!("{v:?} {:?} {:?}", made.get(&1), made.get(&2))
}

pub fn run() -> String {
    let mut seen = Vec::new();
    let a = steps(&[1, 2, 3, 4, 6], &mut seen);
    format!("{a}\n{seen:?}\n{}\n", in_place())
}
