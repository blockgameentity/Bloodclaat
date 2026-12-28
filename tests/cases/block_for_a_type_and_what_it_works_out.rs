//! A type with a copy per argument, as one block says a type two steps down in its parameter, and a block for it only where
//! its second argument is what the first one works out, `Chain<A, A::Output>`: the copy gets that block too, and one with
//! another second argument does not.
trait Work {
    type Output;
    fn run(&mut self) -> Self::Output;
}
struct Count(u32);
impl Work for Count {
    type Output = String;
    fn run(&mut self) -> String { self.0 += 1; format!("count {}", self.0) }
}
struct Plan(u32);
impl Work for Plan {
    type Output = Count;
    fn run(&mut self) -> Count { self.0 *= 2; Count(self.0) }
}

struct Chain<A, B> { first: A, second: Option<B> }

trait Deep { type End; fn end(&mut self) -> Self::End; }
impl<A: Work, B> Deep for Chain<A, B> where A::Output: Work {
    type End = <A::Output as Work>::Output;
    fn end(&mut self) -> Self::End { self.second = None; self.first.run().run() }
}

trait Ended { fn ended(&self) -> bool { false } fn step(&mut self) -> bool; }
impl<A: Work> Ended for Chain<A, A::Output> {
    fn ended(&self) -> bool { self.second.is_some() }
    fn step(&mut self) -> bool { self.second = Some(self.first.run()); self.ended() }
}

fn main() {
    let mut a = Chain { first: Plan(3), second: None };
    println!("{} {} {}", a.ended(), a.step(), a.end());
    println!("{} {}", a.ended(), a.step());
    if let Some(c) = &mut a.second { println!("{}", c.run()); }
    let mut b = Chain { first: Plan(5), second: Some(7u8) };
    println!("{} {:?}", b.end(), b.second);
}
