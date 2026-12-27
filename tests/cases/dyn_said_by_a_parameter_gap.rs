// Boxed trait objects whose associated type a parameter of the struct around them says, as aws-smithy-http's
// event stream sender: the enum of a `dyn` is one for the program, and none can be for all that `T` may be.
//@ gap: an associated type that a type parameter says
use std::pin::Pin;

pub trait Stream {
    type Item;
    fn next(self: Pin<&mut Self>) -> Option<Self::Item>;
}

pub trait Marshall {
    type Input;
    fn marshall(&self, input: Self::Input) -> String;
}

pub struct Sender<T, E> {
    input: Pin<Box<dyn Stream<Item = Result<T, E>> + Send>>,
    good: Box<dyn Marshall<Input = T> + Send>,
    bad: Box<dyn Marshall<Input = E> + Send>,
}

impl<T, E> Sender<T, E> {
    pub fn send(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        while let Some(one) = self.input.as_mut().next() {
            out.push(match one { Ok(v) => self.good.marshall(v), Err(e) => self.bad.marshall(e) });
        }
        out
    }
}

pub struct Numbers(u32);
impl Stream for Numbers {
    type Item = Result<u32, String>;
    fn next(mut self: Pin<&mut Self>) -> Option<Self::Item> {
        self.0 += 1;
        match self.0 { 1 => Some(Ok(7)), 2 => Some(Err("two".to_string())), _ => None }
    }
}
pub struct Words(bool);
impl Stream for Words {
    type Item = Result<String, String>;
    fn next(mut self: Pin<&mut Self>) -> Option<Self::Item> { if self.0 { None } else { self.0 = true; Some(Ok("word".to_string())) } }
}

pub struct Number;
impl Marshall for Number { type Input = u32; fn marshall(&self, input: u32) -> String { format!("number {input}") } }
pub struct Text;
impl Marshall for Text { type Input = String; fn marshall(&self, input: String) -> String { format!("text {input}") } }

/// What is said in full is an enum of its own.
pub fn told(mut from: Pin<Box<dyn Stream<Item = Result<u32, String>>>>) -> u32 {
    let mut sum = 0;
    while let Some(one) = from.as_mut().next() { sum += one.unwrap_or(100); }
    sum
}

pub fn run() -> String {
    let mut a = Sender { input: Box::pin(Numbers(0)), good: Box::new(Number), bad: Box::new(Text) };
    let mut b = Sender { input: Box::pin(Words(false)), good: Box::new(Text), bad: Box::new(Text) };
    format!("{:?} {:?} {}", a.send(), b.send(), told(Box::pin(Numbers(0))))
}
