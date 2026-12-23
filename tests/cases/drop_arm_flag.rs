//! What a match arm or `if let` binds and moves on only some paths ends where it went, or else
//! with the arm.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn eat(x: Loud) {
    println!("eat {}", x.id);
}

fn arm(id: u32, give: bool) -> u32 {
    match Some(Loud { id }) {
        Some(held) => {
            if give {
                eat(held);
            }
            println!("arm end");
        }
        None => {}
    }
    println!("after");
    id
}

fn bare(id: u32, give: bool) -> u32 {
    let n = match Some(Loud { id }) {
        Some(held) => if give { eat(held); 1 } else { 2 },
        None => 0,
    };
    println!("after {n}");
    n
}

fn iflet(id: u32) -> u32 {
    let mut kept = Vec::new();
    for i in 0..3u32 {
        if let Some(held) = Some(Loud { id: id + i }) {
            if i == 1 {
                kept.push(held);
            }
            println!("round {i}");
        }
    }
    println!("kept {}", kept.len());
    kept.len() as u32
}

pub fn run() -> String {
    let a = arm(1, true) + arm(2, false);
    println!("-");
    let b = bare(3, true) + bare(4, false);
    println!("-");
    let c = iflet(10);
    format!("{a} {b} {c}\n")
}
