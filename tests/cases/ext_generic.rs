// Generic default methods of a trait that extends another and names its type, `impl<T: Flow> FlowExt for T {}`:
// what they make holds the value, and is one again.
trait Flow {
    type Item;

    fn step(&mut self) -> Option<Self::Item>;
}

trait FlowExt: Flow {
    fn then<U>(self, other: U) -> Then<Self, U>
    where
        U: Flow<Item = Self::Item>,
        Self: Sized,
    {
        Then { first: Some(self), second: other }
    }

    fn change<B, F>(self, f: F) -> Change<Self, F>
    where
        F: FnMut(Self::Item) -> B,
        Self: Sized,
    {
        Change { flow: self, f }
    }

    fn all(mut self) -> Vec<Self::Item>
    where
        Self: Sized,
    {
        let mut out = Vec::new();
        while let Some(item) = self.step() {
            out.push(item);
        }
        out
    }

    fn second(&mut self) -> Option<Self::Item> {
        self.step()?;
        self.step()
    }
}

impl<T: ?Sized> FlowExt for T where T: Flow {}

struct Then<A, B> {
    first: Option<A>,
    second: B,
}

impl<A, B> Flow for Then<A, B>
where
    A: Flow,
    B: Flow<Item = A::Item>,
{
    type Item = A::Item;

    fn step(&mut self) -> Option<A::Item> {
        if let Some(first) = &mut self.first {
            if let Some(item) = first.step() {
                return Some(item);
            }
            self.first = None;
        }
        self.second.step()
    }
}

struct Change<A, F> {
    flow: A,
    f: F,
}

impl<A, B, F> Flow for Change<A, F>
where
    A: Flow,
    F: FnMut(A::Item) -> B,
{
    type Item = B;

    fn step(&mut self) -> Option<B> {
        let item = self.flow.step()?;
        Some((self.f)(item))
    }
}

struct Up {
    at: u32,
    to: u32,
}

impl Flow for Up {
    type Item = u32;

    fn step(&mut self) -> Option<u32> {
        if self.at == self.to {
            return None;
        }
        self.at += 1;
        Some(self.at)
    }
}

struct Listed(Vec<u32>);

impl Flow for Listed {
    type Item = u32;

    fn step(&mut self) -> Option<u32> {
        self.0.pop()
    }
}

fn main() {
    let up = |at, to| Up { at, to };
    println!("{:?}", up(0, 2).then(Listed(vec![7, 8, 9])).all());
    println!("{:?}", up(0, 2).then(up(4, 6)).then(Listed(vec![1])).all());
    println!("{:?}", up(0, 3).change(|n| n * 10).all());
    let mut both = up(0, 1).then(up(5, 9));
    println!("{:?} {:?}", both.second(), both.step());
}
