//! A trait written for `Pin<P>` of any pointer, as `Stream` of futures-core is: it hands on to what is pinned.
use std::ops::DerefMut;
use std::pin::Pin;

trait Steps {
    type Item;
    fn step(self: Pin<&mut Self>, by: u32) -> Option<Self::Item>;
    fn left(&self) -> u32;
}

impl<S: ?Sized + Steps + Unpin> Steps for &mut S {
    type Item = S::Item;
    fn step(mut self: Pin<&mut Self>, by: u32) -> Option<Self::Item> {
        S::step(Pin::new(&mut **self), by)
    }
    fn left(&self) -> u32 {
        (**self).left()
    }
}

impl<P> Steps for Pin<P>
where
    P: DerefMut + Unpin,
    P::Target: Steps,
{
    type Item = <P::Target as Steps>::Item;
    fn step(self: Pin<&mut Self>, by: u32) -> Option<Self::Item> {
        self.get_mut().as_mut().step(by)
    }
    fn left(&self) -> u32 {
        (**self).left()
    }
}

struct Count(u32);

impl Steps for Count {
    type Item = u32;
    fn step(mut self: Pin<&mut Self>, by: u32) -> Option<u32> {
        self.0 = self.0.checked_sub(by)?;
        Some(self.0)
    }
    fn left(&self) -> u32 {
        self.0
    }
}

struct Names(Vec<String>);

impl Steps for Names {
    type Item = u32;
    fn step(mut self: Pin<&mut Self>, by: u32) -> Option<u32> {
        self.0.pop().map(|name| name.len() as u32 * by)
    }
    fn left(&self) -> u32 {
        self.0.len() as u32
    }
}

fn drain<S: Steps<Item = u32> + Unpin>(mut steps: S) -> u32 {
    let mut sum = 0;
    while let Some(n) = Pin::new(&mut steps).step(2) {
        sum += n;
    }
    sum * 100 + steps.left()
}

fn main() {
    println!("{}", drain(Box::pin(Count(9))));
    let mut count = Count(7);
    println!("{:?}", Pin::new(&mut count).step(1));
    println!("{}", drain(Pin::new(&mut count)));
    println!("{}", count.left());
    let all: Vec<Pin<Box<dyn Steps<Item = u32>>>> = vec![Box::pin(Count(5)), Box::pin(Names(vec!["ab".into(), "cde".into()]))];
    for mut one in all {
        println!("{:?} {}", one.as_mut().step(1), one.left());
        println!("{}", drain(one));
    }
}
