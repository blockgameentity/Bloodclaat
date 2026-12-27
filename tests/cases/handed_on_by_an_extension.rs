//! Methods that an extension trait gives everything of another trait, called on a type parameter, where all they do is
//! call that trait's own, as `poll_unpin` and `poll_next_unpin` of futures-util are.
use std::pin::Pin;

pub trait Steps {
    type Item;
    fn step(self: Pin<&mut Self>, by: &mut u32) -> Option<Self::Item>;
}

pub struct Count(u32);

impl Steps for Count {
    type Item = u32;
    fn step(mut self: Pin<&mut Self>, by: &mut u32) -> Option<u32> {
        *by += 1;
        self.0 = self.0.checked_sub(*by)?;
        Some(self.0)
    }
}

pub trait StepsExt: Steps {
    fn step_unpin(&mut self, by: &mut u32) -> Option<Self::Item>
    where
        Self: Unpin,
    {
        Pin::new(self).step(by)
    }

    /// One that does more.
    fn twice_unpin(&mut self, by: &mut u32) -> Option<Self::Item>
    where
        Self: Unpin,
    {
        *by += 1;
        Pin::new(self).step(by)
    }
}

impl<T: ?Sized + Steps> StepsExt for T {}

pub struct First<S> {
    of: Option<S>,
}

impl<S: Steps + Unpin> First<S> {
    fn first(&mut self, by: &mut u32) -> (Option<S::Item>, S) {
        let item = {
            let s = self.of.as_mut().expect("asked twice");
            s.step_unpin(by)
        };
        (item, self.of.take().unwrap())
    }
}

pub struct All<S> {
    list: Vec<S>,
}

impl<S: Steps + Unpin> Steps for All<S> {
    type Item = (usize, S::Item);
    fn step(mut self: Pin<&mut Self>, by: &mut u32) -> Option<(usize, S::Item)> {
        for at in 0..self.list.len() {
            if let Some(x) = self.list[at].step_unpin(by) {
                return Some((at, x));
            }
        }
        None
    }
}

fn main() {
    let mut by = 0;
    let mut first = First { of: Some(Count(9)) };
    let (item, mut rest) = first.first(&mut by);
    println!("{item:?} {} {by} {}", rest.0, first.of.is_none());
    println!("{:?} {by}", rest.twice_unpin(&mut by));
    let mut all = All { list: vec![Count(1), Count(20), Count(9)] };
    println!("{:?}", all.step_unpin(&mut by));
    println!("{:?} {by}", Pin::new(&mut all).step(&mut by));
    println!("{} {} {}", all.list[0].0, all.list[1].0, all.list[2].0);
}
