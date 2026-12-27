// `and_then` into a generic getter that reads its answer out of a `dyn Any`: the copy for the type answers a value.
// The same out of a trait's method with an answer of its own, kept while what it walked is dropped.
use std::any::Any;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::Arc;

#[derive(Debug)]
struct Skew(i64);
#[derive(Debug)]
struct Sender(Arc<String>);

struct Response {
    extensions: Vec<Box<dyn Any>>,
}
impl Response {
    fn extension<T: 'static>(&self) -> Option<&T> {
        for e in &self.extensions {
            if let Some(v) = e.downcast_ref::<T>() {
                return Some(v);
            }
        }
        None
    }
}
struct Ctx {
    response: Option<Response>,
}
impl Ctx {
    fn response(&self) -> Option<&Response> {
        self.response.as_ref()
    }
}
fn classify(ctx: &Ctx) -> String {
    let Some(skew) = ctx.response().and_then(|r| r.extension::<Skew>()) else {
        return "no skew".to_string();
    };
    if skew.0.abs() <= 4 { format!("small {}", skew.0) } else { "large".to_string() }
}

#[derive(Debug)]
enum Value<T> {
    Set(T),
    Unset,
}
trait Store: Sized + 'static {
    type Returned<'a>;
    type Stored: Debug;
    fn merge(iter: Items<'_, Self>) -> Self::Returned<'_>;
}
struct Replace<U>(PhantomData<U>);
impl<U: Debug + 'static> Store for Replace<U> {
    type Returned<'a> = Option<&'a U>;
    type Stored = Value<U>;
    fn merge(mut iter: Items<'_, Self>) -> Option<&U> {
        iter.next().and_then(|item| match item {
            Value::Set(item) => Some(item),
            Value::Unset => None,
        })
    }
}
struct Items<'a, T> {
    layers: std::slice::Iter<'a, Box<dyn Any>>,
    t: PhantomData<T>,
}
impl<'a, T: Store> Iterator for Items<'a, T> {
    type Item = &'a T::Stored;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let layer = self.layers.next()?;
            if let Some(v) = layer.downcast_ref::<T::Stored>() {
                return Some(v);
            }
        }
    }
}
struct Bag {
    layers: Vec<Box<dyn Any>>,
}
impl Bag {
    fn load<T: Store>(&self) -> T::Returned<'_> {
        T::merge(Items { layers: self.layers.iter(), t: PhantomData })
    }
}

fn main() {
    for n in [3, 9] {
        println!("{}", classify(&Ctx { response: Some(Response { extensions: vec![Box::new(1u8), Box::new(Skew(n))] }) }));
    }
    println!("{}", classify(&Ctx { response: Some(Response { extensions: Vec::new() }) }));
    println!("{}", classify(&Ctx { response: None }));
    let bag = Bag { layers: vec![Box::new(Value::Set(Skew(5))), Box::new(Value::Set(Sender(Arc::new("one".to_string()))))] };
    println!("{:?}", bag.load::<Replace<Sender>>().map(|s| s.0.len()));
    println!("{:?}", bag.load::<Replace<Skew>>().map(|s| s.0));
    let unset = Bag { layers: vec![Box::new(Value::<Skew>::Unset)] };
    println!("{:?} {:?}", unset.load::<Replace<Skew>>().is_none(), unset.load::<Replace<Sender>>().is_none());
}
