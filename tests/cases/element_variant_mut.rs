// A variant opened by get_mut, last_mut or find and changed through its parts.
use std::collections::HashMap;
enum Kind { Request(Request), Other }
struct Request { headers: Vec<String> }
enum Command { Barrier(Vec<u32>), Draw(u32) }
fn with_request(m: &mut HashMap<u32, Kind>, h: u32, s: &str) -> Option<usize> {
    match m.get_mut(&h) {
        Some(Kind::Request(r)) => { r.headers.push(s.to_string()); Some(r.headers.len()) }
        _ => None,
    }
}
fn barrier(commands: &mut Vec<Command>, b: u32) {
    if b > 0
        && let Some(Command::Barrier(prev)) = commands.last_mut()
        && prev.len() < 2
    {
        prev.push(b);
        return;
    }
    commands.push(Command::Barrier(vec![b]));
}
enum Barrier { Memory { src: u32, dst: u32 }, Exec }
fn merge(prev: &mut Vec<Barrier>, a: u32, b: u32) -> bool {
    if let Some(Barrier::Memory { src, dst }) = prev.iter_mut().find(|p| matches!(p, Barrier::Memory { .. })) {
        *src |= a;
        *dst |= b;
        return true;
    }
    false
}
fn main() {
    let mut bs = vec![Barrier::Exec, Barrier::Memory { src: 1, dst: 2 }];
    println!("{}", merge(&mut bs, 4, 8));
    for x in &bs { match x { Barrier::Memory { src, dst } => println!("M {src} {dst}"), Barrier::Exec => println!("E") } }
    let mut m = HashMap::new();
    m.insert(1, Kind::Request(Request { headers: Vec::new() }));
    m.insert(2, Kind::Other);
    println!("{:?} {:?} {:?}", with_request(&mut m, 1, "a"), with_request(&mut m, 1, "b"), with_request(&mut m, 2, "c"));
    let mut c = vec![Command::Draw(0)];
    for b in [1, 2, 3, 4] { barrier(&mut c, b); }
    for x in &c { match x { Command::Barrier(v) => println!("B {v:?}"), Command::Draw(d) => println!("D {d}") } }
}
