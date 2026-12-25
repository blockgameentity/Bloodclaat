use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

trait Obj {
    fn name(&self) -> String;
}

struct Held<I, U> {
    n: Arc<Mutex<u32>>,
    u: U,
    _p: PhantomData<fn(&I)>,
}

struct Surface;

impl<I: 'static, U: std::fmt::Debug> Obj for Held<I, U> {
    fn name(&self) -> String {
        format!("{} {:?}", self.n.lock().unwrap(), self.u)
    }
}

fn made<I: 'static, U: std::fmt::Debug + 'static>(n: Arc<Mutex<u32>>, u: U) -> Arc<dyn Obj> {
    Arc::new(Held::<I, U> { n, u, _p: PhantomData })
}

fn main() {
    let n = Arc::new(Mutex::new(1));
    let a = made::<Surface, u32>(n.clone(), 5);
    let b = made::<Surface, &'static str>(n.clone(), "text");
    let c = a.clone();
    *n.lock().unwrap() += 40;
    println!("{} / {} / {}", a.name(), b.name(), c.name());
    drop(a);
    println!("{} {}", Arc::strong_count(&n), c.name());
    drop(c);
    println!("{}", Arc::strong_count(&n));
    {
        let kept: Vec<Arc<dyn Obj>> = vec![b, made::<Surface, u32>(n.clone(), 9)];
        println!("{} {}", Arc::strong_count(&n), kept.len());
    }
    println!("{}", Arc::strong_count(&n));
}
