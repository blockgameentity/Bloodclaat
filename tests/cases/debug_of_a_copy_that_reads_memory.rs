// A derived Debug of a struct that holds a chosen generic type, whose own Debug reads a shared list.
use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
#[derive(Clone, Debug)]
struct Plugins {
    count: Arc<AtomicU32>,
}
#[derive(Debug)]
struct Operation<I, O> {
    name: &'static str,
    plugins: Plugins,
    _phantom: PhantomData<(I, O)>,
}
impl<I: Into<u32>, O: From<u32>> Operation<I, O> {
    fn run(&self, i: I) -> O {
        self.plugins.count.fetch_add(1, Ordering::SeqCst);
        O::from(i.into())
    }
}
#[derive(Debug)]
struct Client {
    operation: Operation<u8, u64>,
}
fn main() {
    let c = Client {
        operation: Operation {
            name: "get",
            plugins: Plugins {
                count: Arc::new(AtomicU32::new(3)),
            },
            _phantom: PhantomData,
        },
    };
    println!("{} {:?}", c.operation.run(7u8), c);
}
