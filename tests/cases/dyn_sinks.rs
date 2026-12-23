pub struct Fault { at: u32 }

pub trait Sink {
    fn report(&mut self, f: Fault);
}
impl Sink for () {
    fn report(&mut self, _f: Fault) {}
}
impl Sink for Option<Fault> {
    fn report(&mut self, f: Fault) { self.get_or_insert(f); }
}
impl Sink for Vec<Fault> {
    fn report(&mut self, f: Fault) { self.push(f); }
}

fn check(n: u32, sink: &mut dyn Sink) {
    for i in 0..n { if i % 2 == 1 { sink.report(Fault { at: i }); } }
}

fn twice(n: u32, sink: &mut dyn Sink) {
    check(n, sink);
    check(n + 2, sink);
}

fn lists() -> String {
    let mut all = Vec::new();
    let mut first: Option<Fault> = None;
    let mut none = ();
    twice(5, &mut all);
    twice(5, &mut first);
    twice(5, &mut none);
    let places: Vec<u32> = all.iter().map(|f| f.at).collect();
    format!("{places:?} {:?}", first.map(|f| f.at))
}

pub struct Count { n: u32 }
impl Sink for Count {
    fn report(&mut self, f: Fault) { self.n += f.at; }
}
struct Holder { count: Count }
fn through(h: &mut Holder) -> u32 {
    check(6, &mut h.count);
    7
}

pub fn run() -> String {
    let mut h = Holder { count: Count { n: 0 } };
    let a = through(&mut h) + through(&mut h);
    format!("{} {a} {}", lists(), h.count.n)
}
