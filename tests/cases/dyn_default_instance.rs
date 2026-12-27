//! A factory behind a trait object that answers the default instance of its message, which holds an
//! atomic, as `&dyn Message`: the reflection of protobuf's generated messages.
use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Default)]
struct Cached {
    size: AtomicUsize,
}

impl Cached {
    const fn new() -> Cached {
        Cached { size: AtomicUsize::new(0) }
    }
    fn add(&self, n: usize) -> usize {
        self.size.fetch_add(n, Ordering::Relaxed)
    }
}

trait MessageDyn {
    fn name(&self) -> String;
    fn sized(&self, n: usize) -> usize;
}

trait Message: MessageDyn + Default + 'static {
    fn default_instance() -> &'static Self;
}

#[derive(Debug, Default)]
struct Gauge {
    value: Option<u32>,
    cached: Cached,
}

impl Gauge {
    fn cached(&self) -> &Cached {
        &self.cached
    }
}

#[derive(Debug, Default)]
struct Label {
    text: String,
    cached: Cached,
}

impl Label {
    fn cached(&self) -> &Cached {
        &self.cached
    }
}

impl MessageDyn for Gauge {
    fn name(&self) -> String {
        format!("gauge {:?}", self.value)
    }
    fn sized(&self, n: usize) -> usize {
        self.cached().add(n)
    }
}

impl MessageDyn for Label {
    fn name(&self) -> String {
        format!("label {:?}", self.text)
    }
    fn sized(&self, n: usize) -> usize {
        self.cached().add(n)
    }
}

impl Message for Gauge {
    fn default_instance() -> &'static Gauge {
        static instance: Gauge = Gauge { value: None, cached: Cached::new() };
        &instance
    }
}

impl Message for Label {
    fn default_instance() -> &'static Label {
        static instance: Label = Label { text: String::new(), cached: Cached::new() };
        &instance
    }
}

trait Factory: Send + Sync + 'static {
    fn new_instance(&self) -> Box<dyn MessageDyn>;
    fn default_instance(&self) -> &dyn MessageDyn;
}

struct FactoryOf<M>(PhantomData<fn() -> M>);

impl<M: Message> Factory for FactoryOf<M> {
    fn new_instance(&self) -> Box<dyn MessageDyn> {
        let m: M = Default::default();
        Box::new(m)
    }
    fn default_instance(&self) -> &dyn MessageDyn {
        M::default_instance() as &dyn MessageDyn
    }
}

struct Descriptor {
    factory: Option<Box<dyn Factory>>,
}

impl Descriptor {
    fn default_instance(&self) -> Option<&dyn MessageDyn> {
        match &self.factory {
            Some(f) => Some(f.default_instance()),
            None => None,
        }
    }
}

fn main() {
    let all = [
        Descriptor { factory: Some(Box::new(FactoryOf::<Gauge>(PhantomData))) },
        Descriptor { factory: Some(Box::new(FactoryOf::<Label>(PhantomData))) },
        Descriptor { factory: None },
    ];
    for d in &all {
        match d.default_instance() {
            Some(m) => println!("{} {}", m.name(), m.sized(3)),
            None => println!("none"),
        }
    }
    // The instance is one, whoever asks for it.
    println!("{} {}", Gauge::default_instance().sized(1), Label::default_instance().sized(1));
    if let Some(f) = &all[0].factory {
        println!("{} {}", f.new_instance().sized(9), f.default_instance().sized(0));
    }
}
