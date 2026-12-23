//! What a condition, a `?` or a bare closure body borrows from a temporary ends where Rust ends it,
//! and `if let` takes a value out of any enum whose other variants hold nothing.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

impl Loud {
    fn get(&self) -> Option<&u32> {
        println!("get {}", self.id);
        Some(&self.id)
    }
}

enum Either {
    Held(Loud),
    Number(u32),
}

fn loud(id: u32) -> Loud {
    println!("make {id}");
    Loud { id }
}

fn open(id: u32) -> Result<Loud, u32> {
    if id % 2 == 0 { Err(id) } else { Ok(loud(id)) }
}

fn pick(id: u32) -> Either {
    if id % 2 == 0 { Either::Number(id) } else { Either::Held(loud(id)) }
}

fn taken(id: u32) -> u32 {
    if let Ok(held) = open(id) {
        println!("in {}", held.id);
    }
    if let Either::Held(held) = pick(id) {
        println!("in {}", held.id);
    }
    println!("after");
    id
}

fn scrutinee(id: u32) -> u32 {
    if let Some(&v) = loud(id).get() {
        println!("then {v}");
    }
    println!("after if");
    let mut n = 0;
    while let Some(&v) = loud(id + 1 + n).get() {
        println!("round {v}");
        n += 1;
        if n == 2 {
            break;
        }
    }
    println!("after while");
    n
}

fn say(x: u32) -> Option<u32> {
    println!("say {x}");
    if x > 100 { None } else { Some(x) }
}

fn tried(x: u32) -> Option<u32> {
    let n = say(x)? + loud(x + 1).id;
    println!("mid {n}");
    Some(say(x + 2)? + loud(x + 3).id)
}

fn closures() -> u32 {
    let v: Vec<u32> = (0..2u32).map(|i| loud(i + 40).id).collect();
    println!("after map");
    v.iter().sum()
}

pub fn run() -> String {
    let a = taken(1) + taken(2);
    println!("-");
    let b = scrutinee(10);
    println!("-");
    let c = tried(1);
    let d = tried(200);
    println!("-");
    let e = closures();
    format!("{a} {b} {c:?} {d:?} {e}\n")
}
