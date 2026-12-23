//! `dyn Trait` is an enum of every implementer, and a method call picks one.
trait Shape {
    fn area(&self) -> u32;
    fn grow(&mut self, by: u32);
    fn name(&self) -> &'static str;
    fn finish(self: Box<Self>) -> u32;
}

fn twice<T: Shape + ?Sized>(s: &T) -> u32 {
    s.area() * 2
}

struct Square {
    side: u32,
}

struct Line {
    len: u32,
    grown: u32,
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
    fn grow(&mut self, by: u32) {
        self.side += by;
    }
    fn name(&self) -> &'static str {
        "square"
    }
    fn finish(self: Box<Self>) -> u32 {
        self.area() + 1
    }
}

impl Shape for Line {
    fn area(&self) -> u32 {
        self.len
    }
    fn grow(&mut self, by: u32) {
        self.len += by;
        self.grown += 1;
    }
    fn name(&self) -> &'static str {
        "line"
    }
    fn finish(self: Box<Self>) -> u32 {
        self.area() + 1
    }
}

fn show(s: &dyn Shape) -> String {
    format!("{}={}", s.name(), s.area())
}

fn pick(n: u32) -> Box<dyn Shape> {
    if n % 2 == 0 {
        Box::new(Square { side: n })
    } else {
        Box::new(Line { len: n, grown: 0 })
    }
}

fn bump(s: &mut dyn Shape) {
    s.grow(10);
}

mod dots {
    pub struct Dot;

    impl super::Shape for Dot {
        fn area(&self) -> u32 {
            1
        }
        fn grow(&mut self, _by: u32) {}
        fn name(&self) -> &'static str {
            "dot"
        }
        fn finish(self: Box<Self>) -> u32 {
            100
        }
    }
}

struct Scene {
    shapes: Vec<Box<dyn Shape>>,
}

pub fn run() -> String {
    let mut scene = Scene { shapes: Vec::new() };
    for n in 1..5u32 {
        scene.shapes.push(pick(n));
    }
    for s in scene.shapes.iter_mut() {
        s.grow(1);
    }
    scene.shapes.push(Box::new(dots::Dot));
    scene.shapes[0].grow(2);
    let mut one = pick(6);
    bump(&mut *one);
    let mut out = String::new();
    for s in &scene.shapes {
        out.push_str(&show(&**s));
        out.push_str("\n");
    }
    let generic = twice(&*one);
    let finished = pick(3).finish() + pick(4).finish();
    out.push_str(&format!("{generic} {finished}\n"));
    let square = Square { side: 3 };
    format!("{out}{} {} {}\n", show(one.as_ref()), show(&square), square.side)
}
