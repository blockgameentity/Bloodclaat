//! Temporaries with drop work end where Rust ends them: with the statement, the condition or the
//! arm that made them, or with the block where a `let` borrows one.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

impl Loud {
    fn get(&self) -> u32 {
        println!("get {}", self.id);
        self.id
    }
}

fn loud(id: u32) -> Loud {
    println!("make {id}");
    Loud { id }
}

fn say(x: u32) -> u32 {
    println!("say {x}");
    x
}

fn extended() -> u32 {
    let a = &loud(1);
    let b = &mut loud(2);
    println!("both");
    a.id + b.id
}

fn statements() -> u32 {
    let n = loud(3).get() + 1;
    println!("after let {n}");
    say(loud(4).get());
    println!("after eval");
    say(loud(5).id + loud(6).id);
    println!("after two");
    loud(7).get()
}

fn conditions(x: u32) -> u32 {
    if loud(8).get() > x {
        println!("in yes");
    }
    match x {
        0 => say(loud(9).get()),
        _ => say(loud(10).id),
    };
    println!("after match");
    match loud(11).get() {
        11 => println!("eleven"),
        _ => println!("other"),
    }
    println!("end");
    x
}

fn later() -> u32 {
    say(say(12) + loud(13).id)
}

pub fn run() -> String {
    let a = extended();
    println!("-");
    let b = statements();
    println!("-");
    let c = conditions(0);
    format!("{a} {b} {c}\n")
}
