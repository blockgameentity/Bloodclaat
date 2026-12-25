//! What a split is asked of runs once: an iterator that the call steps was stepped twice.
fn next<'a>(left: &mut Vec<&'a str>, calls: &mut u32) -> &'a str {
    *calls += 1;
    left.remove(0)
}

fn main() {
    let mut parts = "a:b;c:d:e;f;g=h=i;j-k;l;m".split(';');
    for s in parts.next().unwrap().split(':') {
        println!("split {s}");
    }
    let back: Vec<&str> = parts.next().unwrap().rsplit(':').collect();
    println!("rsplit {back:?}");
    println!("once {:?}", parts.next().unwrap().split_once(':'));
    println!("once {:?}", parts.next().unwrap().split_once('='));
    println!("rsplit_once {:?}", parts.next().unwrap().rsplit_once('-'));
    println!("left {:?}", parts.collect::<Vec<_>>());

    let mut calls = 0;
    let mut left = vec!["1,2", "3 4  5", "6::7", "x\ny"];
    let n: Vec<u32> = next(&mut left, &mut calls).split(',').map(|n| n.parse().unwrap()).collect();
    println!("{n:?} after {calls}");
    for w in next(&mut left, &mut calls).split_whitespace() {
        print!("[{w}]");
    }
    println!(" after {calls}");
    println!("{:?} after", next(&mut left, &mut calls).splitn(2, "::").collect::<Vec<_>>());
    for l in next(&mut left, &mut calls).lines() {
        println!("line {l}");
    }
    println!("{calls} calls, {} left", left.len());
}
