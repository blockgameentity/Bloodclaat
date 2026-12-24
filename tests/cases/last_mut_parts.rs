// last_mut of a list opened as a tuple, one part by value and one by `ref mut`.
use std::collections::HashMap;
fn main() {
    let mut cooldowns: HashMap<u32, (u64, u32)> = [(1, (5, 0)), (2, (50, 0)), (3, (1, 2))].into_iter().collect();
    let now = 10u64;
    cooldowns.retain(|_, &mut (until, strike)| strike != 0 || now < until);
    let mut keys: Vec<u32> = cooldowns.keys().copied().collect();
    keys.sort();
    println!("{keys:?}");
    let succ = [vec![1usize, 2], vec![2], vec![0usize; 0]];
    let mut path = vec![(0usize, 0usize)];
    let mut seen = vec![true, false, false];
    let mut order = vec![0];
    while let Some(&mut (b, ref mut next)) = path.last_mut() {
        let Some(&s) = succ[b].get(*next) else {
            path.pop();
            continue;
        };
        *next += 1;
        if !seen[s] {
            seen[s] = true;
            order.push(s);
            path.push((s, 0));
        }
    }
    println!("{order:?}");
}
