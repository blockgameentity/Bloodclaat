//! What a reference leads to is no temporary, however the reference was come by.
struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Build {
    names: Vec<u32>,
    loud: Loud,
}

impl Build {
    fn add(&mut self, n: u32) -> &mut Build {
        self.names.push(n);
        self
    }
    fn get(&self) -> &Loud {
        &self.loud
    }
}

fn first(l: &Loud) -> u32 {
    l.0
}

pub fn run() -> String {
    let mut b = Build { names: Vec::new(), loud: Loud(9) };
    b.add(1);
    b.add(2);
    let n = b.add(3).names.len();
    let x = first(b.get()) + b.get().0;
    match *b.get() {
        Loud(v) => println!("saw {v}"),
    }
    println!("end");
    format!("{n} {x}\n")
}
