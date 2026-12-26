//! A bound on an associated type whose trait has an associated type of its own, as the `Fut::Output: Future` of
//! futures' `Flatten`: `A::Output::Output` is another type than `A::Output`.
pub trait Work {
    type Output;
    fn run(&mut self) -> Option<Self::Output>;
}

pub trait Ended {
    fn ended(&self) -> bool;
}

pub struct Count {
    left: u32,
}

impl Work for Count {
    type Output = String;
    fn run(&mut self) -> Option<String> {
        if self.left == 0 {
            return Some("done".to_string());
        }
        self.left -= 1;
        None
    }
}

/// Works out another piece of work.
pub struct Plan {
    size: u32,
}

impl Work for Plan {
    type Output = Count;
    fn run(&mut self) -> Option<Count> {
        Some(Count { left: self.size })
    }
}

pub enum Flat<A, B> {
    First(A),
    Second(B),
    Empty,
}

impl<A> Work for Flat<A, A::Output>
where
    A: Work,
    A::Output: Work,
{
    type Output = <A::Output as Work>::Output;
    fn run(&mut self) -> Option<Self::Output> {
        loop {
            match self {
                Flat::First(a) => match a.run() {
                    Some(b) => *self = Flat::Second(b),
                    None => return None,
                },
                Flat::Second(b) => {
                    let out = b.run();
                    if out.is_some() {
                        *self = Flat::Empty;
                    }
                    return out;
                }
                Flat::Empty => panic!("run after the end"),
            }
        }
    }
}

impl<A> Ended for Flat<A, A::Output>
where
    A: Work,
    A::Output: Work,
{
    fn ended(&self) -> bool {
        matches!(self, Flat::Empty)
    }
}

/// The two in one go, by a function with the same bounds.
pub fn both<A>(mut a: A) -> (u32, <A::Output as Work>::Output)
where
    A: Work,
    A::Output: Work,
{
    let mut waits = 0;
    let mut second = loop {
        if let Some(b) = a.run() {
            break b;
        }
        waits += 1;
    };
    loop {
        if let Some(out) = second.run() {
            return (waits, out);
        }
        waits += 1;
    }
}

/// Calls the one above with bounds of its own.
pub fn again<A>(a: A) -> (u32, <A::Output as Work>::Output)
where
    A: Work,
    A::Output: Work,
{
    let (waits, out) = both(a);
    (waits * 10, out)
}

fn main() {
    let mut flat = Flat::First(Plan { size: 2 });
    let mut waits = 0;
    let got = loop {
        println!("ended {}", flat.ended());
        if let Some(v) = flat.run() {
            break v;
        }
        waits += 1;
    };
    println!("{got} after {waits}, ended {}", flat.ended());
    println!("{:?}", both(Plan { size: 3 }));
    println!("{:?}", again(Plan { size: 4 }));
}
