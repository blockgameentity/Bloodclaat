// A `&mut` of a value given to a function that takes `&mut dyn`: what is written through it is seen
// by the caller.
trait Blitter {
    fn blit(&mut self, x: u32);
}

fn fill(b: &mut dyn Blitter) {
    b.blit(1);
    b.blit(2);
}

// A value that holds a borrow of its own.
struct Into1<'a> {
    total: &'a mut u32,
}

impl Blitter for Into1<'_> {
    fn blit(&mut self, x: u32) {
        *self.total += x;
    }
}

fn borrowing() {
    let mut total = 0;
    {
        let mut b = Into1 { total: &mut total };
        fill(&mut b);
    }
    println!("borrowing {total}");
}

// A type of the standard library.
impl Blitter for Vec<u32> {
    fn blit(&mut self, x: u32) {
        self.push(x);
    }
}

fn standard() {
    let mut v: Vec<u32> = Vec::new();
    fill(&mut v);
    fill(&mut v);
    println!("standard {v:?}");
}

// A generic type.
struct Kept<T> {
    tag: T,
    all: Vec<u32>,
}

impl<T: std::fmt::Display> Blitter for Kept<T> {
    fn blit(&mut self, x: u32) {
        println!("{} keeps {x}", self.tag);
        self.all.push(x);
    }
}

fn generic() {
    let mut k = Kept { tag: 'k'.to_string(), all: Vec::new() };
    fill(&mut k);
    println!("generic {:?}", k.all);
}

// A value made for the call, which nothing sees after it.
struct Loud;

impl Blitter for Loud {
    fn blit(&mut self, x: u32) {
        println!("loud {x}");
    }
}

struct Said(String);

impl Said {
    fn new(s: &str) -> Said {
        Said(s.to_owned())
    }
}

impl Blitter for Said {
    fn blit(&mut self, x: u32) {
        println!("{} {x}", self.0);
    }
}

fn temporary() {
    fill(&mut Loud);
    fill(&mut Said::new("said"));
}

fn main() {
    borrowing();
    standard();
    temporary();
    generic();
}
