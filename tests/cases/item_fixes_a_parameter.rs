// A struct over an iterator whose blocks name what the iterator yields by a parameter of their own, as
// serde's `SeqDeserializer`: `impl<I, T, E> Source<E> for Items<I, E> where I: Iterator<Item = T>`.
use std::iter::Fuse;
use std::marker::PhantomData;

trait Fault: Sized {
    fn left_over(count: usize) -> Self;
}

#[derive(Debug, PartialEq)]
struct Text(String);

impl Fault for Text {
    fn left_over(count: usize) -> Self {
        Text(format!("{count} left over"))
    }
}

trait Source<E: Fault> {
    fn number(self) -> Result<u32, E>;
}

trait IntoSource<E: Fault> {
    type Source: Source<E>;
    fn into_source(self) -> Self::Source;
}

struct Items<I, E> {
    iter: Fuse<I>,
    count: usize,
    marker: PhantomData<E>,
}

impl<I, E> Items<I, E>
where
    I: Iterator,
{
    fn new(iter: I) -> Self {
        Items { iter: iter.fuse(), count: 0, marker: PhantomData }
    }
}

impl<I, E> Items<I, E>
where
    I: Iterator,
    E: Fault,
{
    fn end(self) -> Result<(), E> {
        let left = self.iter.count();
        if left == 0 { Ok(()) } else { Err(E::left_over(left)) }
    }
}

trait Steps<E> {
    fn step(&mut self) -> Result<Option<u32>, E>;
}

impl<I, T, E> Steps<E> for Items<I, E>
where
    I: Iterator<Item = T>,
    T: IntoSource<E>,
    E: Fault,
{
    fn step(&mut self) -> Result<Option<u32>, E> {
        match self.iter.next() {
            Some(value) => {
                self.count += 1;
                value.into_source().number().map(Some)
            }
            None => Ok(None),
        }
    }
}

impl<I, T, E> Source<E> for Items<I, E>
where
    I: Iterator<Item = T>,
    T: IntoSource<E>,
    E: Fault,
{
    fn number(mut self) -> Result<u32, E> {
        let mut all = 0;
        while let Some(n) = self.step()? {
            all = all * 10 + n;
            if self.count == 3 {
                break;
            }
        }
        self.end()?;
        Ok(all)
    }
}

impl<I, T, E> IntoSource<E> for Items<I, E>
where
    I: Iterator<Item = T>,
    T: IntoSource<E>,
    E: Fault,
{
    type Source = Self;
    fn into_source(self) -> Self {
        self
    }
}

#[derive(Clone)]
struct Digit(u32);

struct DigitSource(u32);

impl Source<Text> for DigitSource {
    fn number(self) -> Result<u32, Text> {
        if self.0 < 10 { Ok(self.0) } else { Err(Text(format!("{} is no digit", self.0))) }
    }
}

impl IntoSource<Text> for Digit {
    type Source = DigitSource;
    fn into_source(self) -> DigitSource {
        DigitSource(self.0)
    }
}

fn items(all: &[u32]) -> Items<std::vec::IntoIter<Digit>, Text> {
    Items::new(all.iter().map(|n| Digit(*n)).collect::<Vec<Digit>>().into_iter())
}

fn main() {
    println!("{:?}", items(&[4, 0, 7]).number());
    println!("{:?}", items(&[4, 11]).number());
    println!("{:?}", items(&[1, 2, 3, 4, 5]).number());
    let mut some = items(&[8, 9]);
    println!("{:?} {:?} {:?} {:?} {}", some.step(), some.step(), some.step(), some.step(), some.count);
    println!("{:?}", some.into_source().number());
}
