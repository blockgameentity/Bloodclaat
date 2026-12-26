//! Layers handed out by an iterator over a first one and a list, and what a trait answers of them out of `dyn Any`.
use std::any::Any;
use std::collections::VecDeque;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;

pub struct Layer {
    name: String,
    items: Vec<Box<dyn Any>>,
}

#[derive(Clone)]
pub struct Frozen(Arc<Layer>);

impl Deref for Frozen {
    type Target = Layer;
    fn deref(&self) -> &Layer {
        &self.0
    }
}

pub struct Layers<'a> {
    head: Option<&'a Layer>,
    tail: std::iter::Rev<std::slice::Iter<'a, Frozen>>,
}

impl<'a> Iterator for Layers<'a> {
    type Item = &'a Layer;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(head) = self.head.take() {
            Some(head)
        } else {
            self.tail.next().map(|t| t.deref())
        }
    }
}

pub trait Store {
    type Returned<'a>;
    fn first(layer: &Layer) -> Self::Returned<'_>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attempts {
    n: u32,
    names: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Fast,
    Slow,
}

pub struct Attempted;
impl Store for Attempted {
    type Returned<'a> = Option<&'a Attempts>;
    fn first(layer: &Layer) -> Option<&Attempts> {
        layer.items.first().and_then(|i| i.downcast_ref::<Attempts>())
    }
}

pub struct Moded;
impl Store for Moded {
    type Returned<'a> = Option<&'a Mode>;
    fn first(layer: &Layer) -> Option<&Mode> {
        layer.items.first().and_then(|i| i.downcast_ref::<Mode>())
    }
}

fn attempts(layer: &Layer) -> Option<&Attempts> {
    Attempted::first(layer)
}

fn mode(layer: &Layer) -> Option<&Mode> {
    Moded::first(layer)
}

#[derive(Clone)]
struct Queue {
    held: VecDeque<Rc<String>>,
}

pub fn run() -> String {
    let top = Layer { name: "top".into(), items: vec![Box::new(Mode::Slow)] };
    let low = Frozen(Arc::new(Layer { name: "low".into(), items: vec![Box::new(Attempts { n: 3, names: vec!["a".into()] })] }));
    let mid = Frozen(Arc::new(Layer { name: "mid".into(), items: vec![Box::new(Mode::Fast)] }));
    let rest = vec![low, mid];
    let mut out = String::new();
    for layer in (Layers { head: Some(&top), tail: rest.iter().rev() }) {
        out += &format!("{} {:?} {:?};", layer.name, attempts(layer), mode(layer).copied());
    }
    let n = attempts(&rest[0]).map(|a| a.names.len() as u32 + a.n);
    let one = Rc::new(String::from("q"));
    let queue = Queue { held: VecDeque::from([one.clone()]) };
    let again = queue.clone();
    drop(queue);
    format!("{out} {n:?} {} {} {one}", again.held[0], again.held.len())
}
