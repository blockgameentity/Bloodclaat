// A trait that extends another and names its type, for a value over an iterator of std's and for a `Box<dyn Flow>`.
trait Flow {
    type Item;

    fn step(&mut self) -> Option<Self::Item>;
}

impl<F: ?Sized + Flow> Flow for Box<F> {
    type Item = F::Item;

    fn step(&mut self) -> Option<F::Item> {
        (**self).step()
    }
}

trait FlowExt: Flow {
    fn then<U>(self, other: U) -> Then<Self, U>
    where
        U: Flow<Item = Self::Item>,
        Self: Sized,
    {
        Then { first: Some(self), second: other }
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

struct Each<I> {
    iter: I,
}

fn checked<T, F: Flow<Item = T>>(flow: F) -> F {
    flow
}

fn each<I>(i: I) -> Each<I::IntoIter>
where
    I: IntoIterator,
{
    checked::<I::Item, _>(Each { iter: i.into_iter() })
}

impl<I: Iterator> Flow for Each<I> {
    type Item = I::Item;

    fn step(&mut self) -> Option<I::Item> {
        self.iter.next()
    }
}

struct Words(u32);

impl Flow for Words {
    type Item = String;

    fn step(&mut self) -> Option<String> {
        self.0 += 1;
        Some(format!("word {}", self.0))
    }
}

struct Same(String);

impl Flow for Same {
    type Item = String;

    fn step(&mut self) -> Option<String> {
        Some(self.0.clone())
    }
}

fn pick(same: bool) -> Box<dyn Flow<Item = String>> {
    if same { Box::new(Same("same".to_string())) } else { Box::new(Words(4)) }
}

fn main() {
    let mut one = each(vec![1, 2, 3]).then(each(vec![9]));
    println!("{:?} {:?} {:?}", one.second(), one.second(), one.step());
    let mut texts = each(vec!["a".to_string(), "b".to_string()]);
    println!("{:?} {:?}", texts.second(), texts.second());
    for same in [true, false] {
        let mut flow = pick(same);
        println!("{:?} {:?}", flow.second(), flow.step());
    }
}
