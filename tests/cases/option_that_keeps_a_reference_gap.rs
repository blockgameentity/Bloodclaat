//@ gap: Outer.poll: a value that keeps a reference beside what it owns
// What an `Option` holds, changed through a `&mut` of it, where it keeps a reference beside a value of a type parameter.
trait Step {
    fn step(&mut self) -> Option<u32>;
}
struct Token {
    limit: std::cell::Cell<u32>,
}
struct Until<'a, F> {
    token: &'a Token,
    inner: F,
}
impl<F: Step> Until<'_, F> {
    fn step(&mut self) -> Option<u32> {
        if self.token.limit.get() == 0 {
            return None;
        }
        self.inner.step()
    }
}
struct Outer<'a, F> {
    run: Option<Until<'a, F>>,
}
impl<F: Step> Outer<'_, F> {
    fn poll(&mut self) -> Option<u32> {
        match self.run.as_mut() {
            Some(fut) => fut.step(),
            None => Some(0),
        }
    }
}
struct Count {
    at: u32,
    seen: Vec<u32>,
}
impl Step for Count {
    fn step(&mut self) -> Option<u32> {
        self.at += 1;
        self.seen.push(self.at);
        Some(self.seen.len() as u32 * 10 + self.at)
    }
}
fn main() {
    let t = Token {
        limit: std::cell::Cell::new(2),
    };
    let mut u = Until {
        token: &t,
        inner: Count {
            at: 0,
            seen: vec![],
        },
    };
    println!("{:?} {:?}", u.step(), u.step());
    t.limit.set(0);
    println!("{:?}", u.step());
    if std::env::args().count() > 5 {
        println!("{:?}", Outer { run: Some(u) }.poll());
    }
}
