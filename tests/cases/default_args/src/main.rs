use std::marker::PhantomData;

struct Layer<S, W = fn() -> u32> {
    write: W,
    hits: u32,
    of: PhantomData<S>,
}

impl<S> Default for Layer<S> {
    fn default() -> Self {
        Layer { write: seven, hits: 0, of: PhantomData }
    }
}

struct Builder<F = u32, W = fn() -> u32> {
    filter: F,
    inner: Layer<Reg, W>,
}

impl Default for Builder {
    fn default() -> Self {
        Builder { filter: 3, inner: Default::default() }
    }
}

struct Reg;

fn seven() -> u32 {
    7
}

fn main() {
    let b = Builder::default();
    println!("{} {} {}", b.filter, (b.inner.write)(), b.inner.hits);
    queued();
    named();
}

// A generic type that is written once per type: its hand-written `Default` comes with it.
struct Queue<N = u32, W = fn() -> u32> {
    held: std::sync::Mutex<Vec<N>>,
    of: W,
}

impl Default for Queue {
    fn default() -> Self {
        Queue { held: Default::default(), of: seven }
    }
}

fn queued() {
    let q = Queue::default();
    q.held.lock().unwrap().push((q.of)());
    println!("{:?}", q.held.lock().unwrap());
}

// An `impl` that writes only the first argument is for the defaults of the others alone.
struct Named<S, N = u32> {
    held: std::sync::Mutex<Vec<N>>,
    of: S,
}

impl<S: Default> Default for Named<S> {
    fn default() -> Self {
        Named { held: Default::default(), of: S::default() }
    }
}

fn named() {
    let a: Named<u8> = Default::default();
    a.held.lock().unwrap().push(4);
    let b: Named<u8, String> = Named { held: Default::default(), of: 2 };
    b.held.lock().unwrap().push("b".to_string());
    println!("{} {:?} {} {:?}", a.of, a.held.lock().unwrap(), b.of, b.held.lock().unwrap());
}
