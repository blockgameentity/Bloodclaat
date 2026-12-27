// Names the translator makes up beside names of the program's that look like them, blocks folded into what they answer, a list of
// values that are not copied, and turned comparisons, also of what is no number.
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
struct Made { made_1: u64, held_2: Vec<u8>, command: String }

#[derive(Debug, Default)]
struct Command { args: Vec<String> }

impl Command {
    fn new(name: &str) -> Command { Command { args: vec![name.to_string()] } }
    fn arg(&mut self, a: &str) -> &mut Command { self.args.push(a.to_string()); self }
    fn run(&mut self) -> usize { self.args.push("run".into()); self.args.len() }
}

fn chained(command: &str) -> usize {
    let first = Command::new(command).arg("a").arg("b").run();
    let made = Command::new("made_1").arg(command).run();
    let made_2 = { let mut c = Command::new("c"); c.arg("d"); c };
    let held_3 = made_2.args.join("+");
    println!("made_2 ${{made_2}} $held_3 {held_3} {}", b"$made_2".len());
    first * 100 + made
}

fn fields(made_1: u64) -> Made {
    let held_2 = vec![1, 2, made_1 as u8];
    let command = String::from("made_1");
    let made = Made { made_1, held_2, command };
    let Made { made_1: a, held_2, .. } = made.clone();
    println!("{a} {held_2:?} {}", made.made_1);
    made
}

struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }

fn dropped() -> usize {
    let n = { let _a = Loud("inner"); let b = Loud("answered"); b.0.len() };
    println!("after {n}");
    let kept = { let x = Loud("kept"); println!("made kept"); x };
    { { println!("within {}", kept.0); } }
    n
}

fn lists() {
    let mut rows: [Vec<u8>; 64] = std::array::from_fn(|_| Vec::new());
    rows[63].push(7);
    let names: [String; 6] = std::array::from_fn(|i| format!("n{i}"));
    let mut calls = 0;
    let counted: [String; 5] = std::array::from_fn(|i| { calls += 1; format!("{i}/{calls}") });
    println!("{} {:?} {names:?} {counted:?} {calls}", rows.iter().filter(|r| r.is_empty()).count(), rows[63]);
    let owned: Vec<String> = (0..6).map(|i| i.to_string()).collect();
    let six: Result<[String; 6], _> = owned.clone().try_into();
    let five: Result<[String; 5], Vec<String>> = owned.try_into();
    println!("{six:?} {five:?}");
}

fn turned(xs: &[f64], limit: f64, name: Option<&str>) -> u32 {
    let mut n = 0;
    for &x in xs { if !(x > limit) { n += 1; } }
    for &x in xs { if !(x == limit) { n += 10; } }
    for &x in xs { if !(x != limit) { n += 100; } }
    if !xs.is_empty() && !(xs.len() > 9) { n += 1000; }
    if !(name == Some("a")) == (n > 0) { n += 10000; }
    n
}

fn loops(words: &[&str]) -> Vec<(usize, String)> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for w in words { *seen.entry(w.to_string()).or_insert(0) += w.len(); }
    for w in words { *seen.entry(w.to_string()).or_default() += 1; }
    let mut all: Vec<(usize, String)> = seen.into_iter().map(|(k, v)| (v, k)).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.iter().filter(|(n, _)| *n > 2).map(|(n, w)| (n * 2, w.to_uppercase())).collect()
}

// The words that made-up names have, bound again further in while the made-up ones are still read after.
fn bound_again(texts: &[&str]) -> usize {
    let first = Command::new("outer").arg(texts[0]).run();
    let mut n = 0;
    for t in texts {
        let made = Command::new(t).arg("inner").arg("b").run();
        let held = Command::new(t).args.len();
        let lent = [made, held, first];
        n += lent.iter().map(|made| { let held = made + Command::new("c").arg("d").run(); held * lent.len() }).sum::<usize>();
        println!("{made} {held} {lent:?} {n}");
    }
    n + first
}

fn main() {
    println!("{}", bound_again(&["p", "q"]));
    println!("{}", chained("x"));
    println!("{:?} {:?}", fields(9), Command::default());
    println!("{}", dropped());
    lists();
    println!("{} {}", turned(&[1.0, f64::NAN, 3.0], 1.0, Some("a")), turned(&[], 0.0, None));
    println!("{:?}", loops(&["one", "two", "one", "a"]));
}
