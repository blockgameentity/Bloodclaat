// A filtered walk that a local holds, cloned and asked again.
struct Running(u64, u64);

fn count(all: &[Running], token: u64, me: u64) -> u64 {
    let running = all.iter().filter(|r| r.0 == token);
    if running.clone().any(|r| r.1 == me) {
        return 0;
    }
    running.count() as u64
}

fn inside(stamped: &[(f64, f64)], from: f64) -> (u64, f64) {
    let inside = stamped.iter().filter(|(t, _)| *t >= from);
    (inside.clone().count() as u64, inside.map(|(_, ms)| ms).sum())
}

fn members(region: &[bool], done: &mut Vec<bool>) -> Vec<usize> {
    let members = (0..region.len()).filter(|&b| region[b]);
    for b in members.clone() {
        done[b] = true;
    }
    members.filter(|&b| b > 0).collect()
}

fn main() {
    let all = vec![Running(1, 2), Running(1, 3), Running(2, 4)];
    println!("{} {}", count(&all, 1, 9), count(&all, 1, 3));
    println!("{:?}", inside(&[(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)], 2.0));
    let mut done = vec![false; 3];
    println!("{:?} {done:?}", members(&[true, false, true], &mut done));
}
