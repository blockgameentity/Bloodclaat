//! A lookup through layers of `dyn Any`, whose answer each kind of storing names: a loan of the item.
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::Arc;

pub trait Store: Sized + Send + Sync + 'static {
    type Returned<'a>: Send + Sync + 'a;
    type Stored: Send + Sync + Debug + 'static;
    fn merge(iter: ItemIter<'_, Self>) -> Self::Returned<'_>;
}

pub trait Storable: Send + Sync + Debug + 'static {
    type Storer: Store;
}

#[derive(Debug)]
pub enum Value<T> {
    Set(T),
    Unset(&'static str),
}

pub struct Replace<U>(PhantomData<U>);

impl<U: Send + Sync + Debug + 'static> Store for Replace<U> {
    type Returned<'a> = Option<&'a U>;
    type Stored = Value<U>;
    fn merge(mut iter: ItemIter<'_, Self>) -> Self::Returned<'_> {
        iter.next().and_then(|item| match item {
            Value::Set(item) => Some(item),
            Value::Unset(_) => None,
        })
    }
}

#[derive(Default)]
pub struct Layer {
    props: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Layer {
    pub fn get<T: Store>(&self) -> Option<&T::Stored> {
        self.props.get(&TypeId::of::<T::Stored>()).map(|b| b.downcast_ref().expect("the type is its key"))
    }
    pub fn put<T: Send + Sync + Debug + 'static>(&mut self, item: T) {
        self.props.insert(TypeId::of::<Value<T>>(), Box::new(Value::Set(item)));
    }
    pub fn unset<T: Send + Sync + Debug + 'static>(&mut self) {
        self.props.insert(TypeId::of::<Value<T>>(), Box::new(Value::<T>::Unset("unset")));
    }
}

pub struct LayerIter<'a> {
    head: Option<&'a Layer>,
    tail: std::iter::Rev<std::slice::Iter<'a, Arc<Layer>>>,
}

impl<'a> Iterator for LayerIter<'a> {
    type Item = &'a Layer;
    fn next(&mut self) -> Option<&'a Layer> {
        if let Some(head) = self.head.take() { Some(head) } else { self.tail.next().map(|l| &**l) }
    }
}

pub struct ItemIter<'a, T> {
    inner: LayerIter<'a>,
    kind: PhantomData<T>,
}

impl<'a, T: Store + 'a> Iterator for ItemIter<'a, T> {
    type Item = &'a T::Stored;
    fn next(&mut self) -> Option<Self::Item> {
        match self.inner.next() {
            Some(layer) => layer.get::<T>().or_else(|| self.next()),
            None => None,
        }
    }
}

pub struct Bag {
    top: Layer,
    tail: Vec<Arc<Layer>>,
}

impl Bag {
    fn layers(&self) -> LayerIter<'_> {
        LayerIter { head: Some(&self.top), tail: self.tail.iter().rev() }
    }
    pub fn load<T: Storable>(&self) -> <T::Storer as Store>::Returned<'_> {
        self.sourced::<T::Storer>()
    }
    pub fn sourced<T: Store>(&self) -> T::Returned<'_> {
        let of_type = ItemIter { inner: self.layers(), kind: PhantomData };
        T::merge(of_type)
    }
}

#[derive(Debug, PartialEq)]
struct Attempts {
    n: u32,
    names: Vec<String>,
}
impl Storable for Attempts {
    type Storer = Replace<Attempts>;
}

#[derive(Debug)]
struct Skew(i64);
impl Storable for Skew {
    type Storer = Replace<Skew>;
}

#[derive(Debug, Clone)]
struct Region(String);
impl Storable for Region {
    type Storer = Replace<Region>;
}

pub fn run() -> String {
    let mut low = Layer::default();
    low.put(Attempts { n: 3, names: vec![String::from("a")] });
    low.put(Skew(-4));
    low.put(Region("north".into()));
    let mut mid = Layer::default();
    mid.put(Skew(9));
    let mut top = Layer::default();
    top.unset::<Region>();
    let bag = Bag { top, tail: vec![Arc::new(low), Arc::new(mid)] };
    let region = bag.load::<Region>().cloned().unwrap_or(Region("none".into()));
    let names = bag.load::<Attempts>().map(|a| a.names.len()).unwrap_or_default();
    format!("{:?} {:?} {:?} {} {}", bag.load::<Attempts>(), bag.load::<Skew>().map(|s| s.0), region, names, bag.load::<Attempts>().is_some_and(|a| a.n == 3))
}
