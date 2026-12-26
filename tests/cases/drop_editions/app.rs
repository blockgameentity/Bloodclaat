//! The same code in edition 2021 and 2024, which end the temporaries of a block's last
//! expression at different points.
pub struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn loud(id: u32) -> Loud {
    println!("make {id}");
    Loud { id }
}

fn id(x: &Loud) -> u32 {
    println!("id {}", x.id);
    x.id
}

fn say(x: u32) -> u32 {
    println!("say {x}");
    x
}

fn two(a: u32, b: u32) -> u32 {
    println!("two");
    a + b
}

fn inner() -> u32 {
    // What a block argument ends with: before 2024 it outlives the call.
    two({ id(&loud(1)) }, say(2))
}

fn whole() -> u32 {
    id(&loud(3))
}

fn arms(x: u32) -> u32 {
    let n = if x > 0 { id(&loud(4)) } else { 0 };
    println!("after if");
    let m = match x {
        0 => 0,
        _ => { say(0); id(&loud(5)) }
    };
    println!("after match");
    { say(1); id(&loud(6)) };
    println!("after block");
    n + m
}

pub fn run() -> String {
    let first = old::run();
    let other = old::otherwise();
    println!("=");
    let a = inner();
    println!("-");
    let b = whole();
    println!("-");
    let c = arms(1);
    println!("{}", moved_in(8));
    format!("{first}{a} {b} {c} {other}\n")
}

struct Around(Loud);

fn look(x: &mut Around, y: u32) -> u32 {
    println!("look {}", x.0.id);
    y
}

/// A local that the last expression moves into its temporary has nothing left to drop.
pub fn moved_in(x: u32) -> u32 {
    let n = if x == 0 {
        0
    } else {
        let other = loud(x);
        look(&mut Around(other), 4)
    };
    println!("after moved");
    n
}
