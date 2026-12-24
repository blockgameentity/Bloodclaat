// A constructor takes the `&mut dyn` it keeps: its caller puts the value in the cell and takes it
// back before the owner is read, also where the answer is a `Result` opened by `?`.
trait Receiver {
    fn open(&mut self, at: u32);
}

struct Collect {
    seen: Vec<u32>,
}

impl Receiver for Collect {
    fn open(&mut self, at: u32) {
        self.seen.push(at);
    }
}

struct Limit<'r> {
    receiver: &'r mut dyn Receiver,
    depth: u32,
}

impl<'r> Limit<'r> {
    fn new(receiver: &'r mut dyn Receiver, depth: u32) -> Self {
        Limit { receiver, depth }
    }

    fn checked(receiver: &'r mut dyn Receiver, depth: u32) -> Result<Self, u32> {
        if depth > 5 {
            return Err(depth);
        }
        Ok(Limit { receiver, depth })
    }

    fn maybe(receiver: &'r mut dyn Receiver, depth: u32) -> Option<Self> {
        if depth == 0 {
            return None;
        }
        Some(Limit { receiver, depth })
    }
}

impl Receiver for Limit<'_> {
    fn open(&mut self, at: u32) {
        self.depth += 1;
        if self.depth < 4 {
            self.receiver.open(at + 1);
        }
    }
}

fn run(start: u32) -> Result<Vec<u32>, u32> {
    let mut collect = Collect { seen: Vec::new() };
    let mut limit = Limit::checked(&mut collect, start)?;
    limit.open(1);
    limit.open(2);
    println!("{}", collect.seen.len());
    Ok(collect.seen)
}

fn step(n: u32) -> Result<u32, u32> {
    if n > 2 {
        Err(n)
    } else {
        Ok(n)
    }
}

// The collector is the caller's: it must hold what was written however this is left.
fn walk(collect: &mut Collect, n: u32) -> Result<u32, u32> {
    let mut limit = Limit::new(collect, 0);
    limit.open(n);
    if n == 1 {
        return Ok(limit.depth);
    }
    let got = step(n)?;
    limit.open(got);
    Ok(limit.depth)
}

fn opened(n: u32) -> Option<usize> {
    let mut collect = Collect { seen: Vec::new() };
    let mut limit = Limit::maybe(&mut collect, n)?;
    limit.open(5);
    println!("{}", collect.seen.len());
    Some(collect.seen.len())
}

fn main() {
    let mut collect = Collect { seen: Vec::new() };
    let mut inner = Limit::new(&mut collect, 0);
    let mut outer = Limit::new(&mut inner, 1);
    outer.open(10);
    outer.open(20);
    outer.open(30);
    println!("{}", outer.depth);
    println!("{}", inner.depth);
    println!("{:?}", collect.seen);
    println!("{:?}", run(2));
    println!("{:?}", run(9));
    let mut kept = Collect { seen: Vec::new() };
    for n in 1..4 {
        println!("{:?}", walk(&mut kept, n));
        println!("{:?}", kept.seen);
    }
    println!("{:?}", opened(0));
    println!("{:?}", opened(1));
}
