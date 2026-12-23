//! A trait that requires downcasting is still a `dyn` for its own methods.
use downcast_rs::Downcast;

trait Shape: Downcast {
    fn area(&self) -> u32;

    fn grow(&mut self, by: u32);
}

struct Square {
    side: u32,
}

impl Downcast for Square {
    fn tag() -> u32 {
        7
    }
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }

    fn grow(&mut self, by: u32) {
        self.side += by;
    }
}

pub fn run() -> String {
    let mut shapes: Vec<Box<dyn Shape>> = Vec::new();
    shapes.push(Box::new(Square { side: 2 }));
    shapes.push(Box::new(Square { side: 3 }));
    for s in shapes.iter_mut() {
        s.grow(1);
    }
    let total: u32 = shapes.iter().map(|s| s.area()).sum();
    format!("{total} {}\n", Square::tag())
}
