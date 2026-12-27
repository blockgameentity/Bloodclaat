//! Function pointers that answer a reference into what they are given, told apart by a number: the
//! accessors of the fields in protobuf's generated descriptors.
use std::sync::atomic::{AtomicUsize, Ordering};

static READ: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Default)]
struct Histogram {
    buckets: Vec<u32>,
    bounds: Vec<u32>,
}

#[derive(Debug, Default)]
struct Family {
    counts: Vec<u32>,
}

struct Accessor<M> {
    name: &'static str,
    get: for<'a> fn(&'a M) -> &'a Vec<u32>,
    get_mut: for<'a> fn(&'a mut M) -> &'a mut Vec<u32>,
}

fn make<M>(name: &'static str, get: for<'a> fn(&'a M) -> &'a Vec<u32>, get_mut: for<'a> fn(&'a mut M) -> &'a mut Vec<u32>) -> Accessor<M> {
    Accessor { name, get, get_mut }
}

impl<M> Accessor<M> {
    fn len(&self, m: &M) -> usize {
        READ.fetch_add(1, Ordering::Relaxed);
        (self.get)(m).len()
    }
    fn first(&self, m: &mut M) -> Option<u32> {
        (self.get_mut)(m).first().copied()
    }
    fn sum(&self, m: &M) -> u32 {
        (self.get)(m).iter().sum::<u32>() + (self.get)(m).last().copied().unwrap_or(100)
    }
}

fn bounds(h: &Histogram) -> &Vec<u32> {
    &h.bounds
}

fn main() {
    let mut h = Histogram { buckets: vec![4, 5], bounds: vec![9] };
    let all = vec![make::<Histogram>("buckets", |h| &h.buckets, |h| &mut h.buckets), make::<Histogram>("bounds", bounds, |h| &mut h.bounds)];
    for a in &all {
        println!("{} {} {:?} {}", a.name, a.len(&h), a.first(&mut h), a.sum(&h));
    }
    let mut f = Family { counts: vec![] };
    let counts = make::<Family>("counts", |f| &f.counts, |f| &mut f.counts);
    println!("{} {} {:?}", counts.name, counts.len(&f), counts.first(&mut f));
    println!("{h:?} {f:?} {}", READ.load(Ordering::Relaxed));
}
