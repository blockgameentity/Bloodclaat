//! Two implementers of one trait with the same name in different modules, and arrays of length 0.
pub trait Shape {
    fn area(&self) -> u32;
}
mod square {
    pub struct Tile(pub u32);
    impl super::Shape for Tile {
        fn area(&self) -> u32 {
            self.0 * self.0
        }
    }
}
mod strip {
    pub struct Tile(pub u32);
    impl super::Shape for Tile {
        fn area(&self) -> u32 {
            self.0 * 3
        }
    }
}

fn step(n: &mut u32) -> u32 {
    *n += 1;
    *n
}

pub fn run() -> String {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(square::Tile(4)), Box::new(strip::Tile(4))];
    let mut out = String::new();
    for s in &shapes {
        out.push_str(&format!("{} ", s.area()));
    }
    let none: [u32; 0] = [7; 0];
    let mut calls = 0;
    let also: [u32; 0] = [step(&mut calls); 0];
    out.push_str(&format!("{} {} {}", none.len(), also.len(), calls));
    out
}
