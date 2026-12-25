trait Shape {
    fn name(&self) -> String;
}

#[derive(Clone)]
struct Square;

#[derive(Clone)]
struct Circle(u32);

impl Shape for Square {
    fn name(&self) -> String {
        "square".to_owned()
    }
}

impl Shape for Circle {
    fn name(&self) -> String {
        format!("circle {}", self.0)
    }
}

enum Holder {
    Plain,
    Other(Box<dyn Shape>),
}

impl Holder {
    fn shape(&self) -> &dyn Shape {
        match self {
            Holder::Plain => &Square {},
            Holder::Other(o) => o.as_ref(),
        }
    }

    fn name(&self) -> String {
        self.shape().name()
    }
}

fn main() {
    let a = Holder::Plain;
    let b = Holder::Other(Box::new(Circle(7)));
    println!("{} {}", a.name(), b.shape().name());
    println!("{} {}", b.name(), a.shape().name());
}
