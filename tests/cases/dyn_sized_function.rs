// A trait used as `dyn` that has a function without `self`, which only a sized type has.

trait Shape {
    fn sides() -> u32
    where
        Self: Sized,
    {
        4
    }
    fn area(&self) -> u32;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

pub fn run() -> String {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(3)), Box::new(Square(4))];
    let areas: u32 = shapes.iter().map(|s| s.area()).sum();
    format!("{} {}", Square::sides(), areas)
}
