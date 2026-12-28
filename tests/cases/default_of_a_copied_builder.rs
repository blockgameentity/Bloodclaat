// `impl Default for Builder`, which is `Builder<(), ()>`, where the builder is written once for each set of
// arguments, as aws-smithy-runtime's OperationBuilder: the impl names the type it is of by that copy's name.
use std::any::Any;
use std::fmt::{self, Debug};
use std::sync::{Arc, Mutex};
use std::marker::PhantomData;

struct Builder<I = (), O = ()> { name: Option<&'static str>, steps: Vec<Box<dyn Any>>, kinds: PhantomData<(I, O)> }

impl Default for Builder {
    fn default() -> Self { Self::new() }
}

impl Builder {
    fn new() -> Self { Self { name: None, steps: Vec::new(), kinds: PhantomData } }
}

impl<I: 'static, O: 'static + Debug> Builder<I, O> {
    fn name(mut self, name: &'static str) -> Self {
        self.name = Some(name);
        self
    }
    fn typed<I2, O2>(self) -> Builder<I2, O2> { Builder { name: self.name, steps: self.steps, kinds: PhantomData } }
    fn step(mut self, given: O) -> Self {
        self.steps.push(Box::new(given));
        self
    }
    fn found(&self) -> Vec<String> {
        self.steps.iter().map(|s| match s.downcast_ref::<O>() { Some(o) => format!("{o:?}"), None => "other".to_string() }).collect()
    }
}

// One whose hand-written Debug locks what it shows is written per type.
struct Seen(Arc<Mutex<Vec<usize>>>);
impl Debug for Seen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "seen {:?}", self.0.lock().unwrap()) }
}
#[derive(Debug)]
struct Operation<I = (), O = ()> { given: Option<I>, made: Option<O>, seen: Seen }
impl Default for Operation {
    fn default() -> Self { Operation { given: Some(()), made: None, seen: Seen(Arc::new(Mutex::new(vec![1]))) } }
}
impl<I: Debug, O: Debug> Operation<I, O> {
    fn giving<I2: Debug>(self, given: I2) -> Operation<I2, O> {
        self.seen.0.lock().unwrap().push(2);
        Operation { given: Some(given), made: self.made, seen: self.seen }
    }
}

fn main() {
    let first = Builder::default().name("get");
    println!("{:?} {}", first.name, first.steps.len());
    let sized: Builder<u8, u32> = Builder::default().name("put").typed();
    println!("{:?}", sized.name);
    println!("{:?}", sized.step(4).step(5).found());
    let told: Builder<u8, String> = Builder::default().step(()).typed::<u8, String>().step("x".to_string());
    println!("{:?} {:?}", told.name, told.found());
    println!("{:?}", Operation::default());
    println!("{:?}", Operation::default().giving(vec![3u8]));
}
