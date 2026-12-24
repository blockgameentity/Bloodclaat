// A chain that only std collects, whose sides run the program: listed one after the other.
struct Frame { passes: Vec<(u32, u32)>, pipes: Vec<(u64, bool)> }
fn lines(frame: &Frame, label: &dyn Fn(u64) -> String) -> std::collections::BTreeSet<String> {
    let passes = frame.passes.iter().map(|(w, h)| format!("pass {w}x{h}"));
    let work = frame.pipes.iter().map(|(p, d)| format!("{} {}", if *d { "dispatch" } else { "draw" }, label(*p)));
    passes.chain(work).collect()
}
fn note(x: u32) -> u32 { println!("note {x}"); x }
fn main() {
    let f = Frame { passes: vec![(1, 2)], pipes: vec![(3, true), (4, false)] };
    for l in lines(&f, &|p| format!("p{p}")) { println!("{l}"); }
    let a = [1u32, 2];
    let b = [3u32, 4];
    let all: Vec<u32> = a.iter().map(|&x| note(x)).chain(b.iter().filter(|&&x| note(x) > 3).copied()).collect();
    println!("{all:?}");
}
