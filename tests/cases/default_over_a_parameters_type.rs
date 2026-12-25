// A default method whose signature names an associated type of its trait's parameter,
// `<I as Marks>::Mark`, in an impl generic over the parameter, in one for a given type, and
// beside an impl that has its own.
trait Marks {
    type Mark;
    fn mark(&self) -> Self::Mark;
}

struct Line(u32);

impl Marks for Line {
    type Mark = u32;
    fn mark(&self) -> u32 {
        self.0
    }
}

trait Context<I: Marks>: Sized {
    fn add(self, _start: &<I as Marks>::Mark, _n: u32) -> Self {
        self
    }
}

struct Nothing(u32);

impl<I: Marks> Context<I> for Nothing {}

struct Kept(u32);

impl<I: Marks> Context<I> for Kept {
    fn add(mut self, _start: &<I as Marks>::Mark, n: u32) -> Self {
        self.0 += n;
        self
    }
}

struct Plain(u32);

impl Context<Line> for Plain {}

fn main() {
    let line = Line(7);
    let start = line.mark();
    let plain = Context::<Line>::add(Plain(4), &start, 3);
    println!("{} {}", start, plain.0);
}
