//! A generic struct that is copied for each type it is used with keeps a value of an associated type of its parameter:
//! the copy says which type that is.
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug)]
struct Opts {
    name: String,
    buckets: Vec<f64>,
}

#[derive(Clone)]
struct Histogram {
    core: Arc<RwLock<Vec<f64>>>,
    name: String,
}

trait Builder: Clone {
    type M: Clone;
    type P: Clone;
    fn build<V: AsRef<str>>(&self, opts: &Self::P, labels: &[V]) -> Result<Self::M, String>;
}

#[derive(Clone, Debug)]
struct HistogramBuilder {}

impl Builder for HistogramBuilder {
    type M = Histogram;
    type P = Opts;
    fn build<V: AsRef<str>>(&self, opts: &Opts, labels: &[V]) -> Result<Histogram, String> {
        if labels.is_empty() {
            return Err(format!("{} has no labels", opts.name));
        }
        let name = labels.iter().fold(opts.name.clone(), |n, l| n + "/" + l.as_ref());
        Ok(Histogram { core: Arc::new(RwLock::new(opts.buckets.clone())), name })
    }
}

struct Core<T: Builder> {
    children: RwLock<HashMap<u64, T::M>>,
    new_metric: T,
    opts: T::P,
}

#[derive(Clone)]
struct Family<T: Builder> {
    v: Arc<Core<T>>,
}

impl<T: Builder> Core<T> {
    fn get<V: AsRef<str>>(&self, hash: u64, labels: &[V]) -> Result<T::M, String> {
        let mut children = self.children.write().unwrap();
        if let Some(metric) = children.get(&hash).cloned() {
            return Ok(metric);
        }
        let metric = self.new_metric.build(&self.opts, labels)?;
        children.insert(hash, metric.clone());
        Ok(metric)
    }
}

impl<T: Builder> Family<T> {
    fn create(new_metric: T, opts: T::P) -> Result<Self, String> {
        let v = Core { children: RwLock::new(HashMap::new()), new_metric, opts };
        Ok(Family { v: Arc::new(v) })
    }
    fn with(&self, hash: u64, labels: &[&str]) -> Result<T::M, String> {
        self.v.get(hash, labels)
    }
}

fn main() {
    let opts = Opts { name: "time".to_string(), buckets: vec![0.5, 1.0] };
    let family = Family::create(HistogramBuilder {}, opts).unwrap();
    let one = family.with(1, &["a", "b"]).unwrap();
    one.core.write().unwrap().push(2.5);
    let again = family.clone().with(1, &["c"]).unwrap();
    println!("{} {:?}", again.name, again.core.read().unwrap());
    println!("{:?} {}", family.with(2, &[]).err(), family.v.children.read().unwrap().len());
    println!("{} {:?}", family.v.opts.name, family.v.opts.buckets);
}
