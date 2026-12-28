// An iterator over the lists that layers hold, newest first, by an associated type with a lifetime, as the config bag of the AWS SDK.
use std::fmt::Debug;
use std::iter::Rev;
use std::marker::PhantomData;
use std::slice;

#[derive(Debug)]
enum Value<T> {
    Set(T),
    Unset(&'static str),
}

trait Store: Sized + 'static {
    type Returned<'a>;
    type Stored: Debug + 'static;
    fn merge_iter(iter: ItemIter<'_, Self>) -> Self::Returned<'_>;
}

struct ItemIter<'a, S: Store> {
    layers: Rev<slice::Iter<'a, S::Stored>>,
}

impl<'a, S: Store> Iterator for ItemIter<'a, S> {
    type Item = &'a S::Stored;
    fn next(&mut self) -> Option<Self::Item> {
        self.layers.next()
    }
}

struct StoreAppend<U>(PhantomData<U>);

impl<U: Debug + 'static> Store for StoreAppend<U> {
    type Returned<'a> = AppendItemIter<'a, U>;
    type Stored = Value<Vec<U>>;
    fn merge_iter(iter: ItemIter<'_, Self>) -> Self::Returned<'_> {
        AppendItemIter { inner: iter, cur: None }
    }
}

struct AppendItemIter<'a, U: Debug + 'static> {
    inner: ItemIter<'a, StoreAppend<U>>,
    cur: Option<Rev<slice::Iter<'a, U>>>,
}

impl<'a, U: Debug + 'static> Iterator for AppendItemIter<'a, U> {
    type Item = &'a U;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(buf) = &mut self.cur {
            match buf.next() {
                Some(item) => return Some(item),
                None => self.cur = None,
            }
        }
        match self.inner.next() {
            None => None,
            Some(Value::Set(u)) => {
                self.cur = Some(u.iter().rev());
                self.next()
            }
            Some(Value::Unset(_)) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Feature {
    name: String,
}

fn feature(name: &str) -> Feature {
    Feature { name: name.to_string() }
}

fn load<S: Store>(layers: &[S::Stored]) -> S::Returned<'_> {
    S::merge_iter(ItemIter { layers: layers.iter().rev() })
}

fn main() {
    let layers = vec![Value::Set(vec![feature("lost")]), Value::Unset("cut"), Value::Set(vec![feature("a"), feature("b")]), Value::Set(vec![]), Value::Set(vec![feature("c")])];
    for f in load::<StoreAppend<Feature>>(&layers) {
        println!("{}", f.name);
    }
    let kept: Vec<Feature> = load::<StoreAppend<Feature>>(&layers).cloned().collect();
    println!("{kept:?} {:?}", layers[1]);
    let numbers = [Value::Set(vec![1u32, 2]), Value::Set(vec![3])];
    println!("{}", load::<StoreAppend<u32>>(&numbers).map(|n| n * 2).sum::<u32>());
}
