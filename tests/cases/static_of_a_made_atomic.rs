//! A `static` within a function whose value a `const fn` makes, an atomic inside: the one instance
//! every call of `default_instance` lends, as in the code protobuf generates.
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Default)]
pub struct CachedSize {
    size: AtomicUsize,
}

impl CachedSize {
    pub const fn new() -> CachedSize {
        CachedSize { size: AtomicUsize::new(0) }
    }
    pub fn get(&self) -> u32 {
        self.size.load(Ordering::Relaxed) as u32
    }
    pub fn set(&self, size: u32) {
        self.size.store(size as usize, Ordering::Relaxed)
    }
}

#[derive(Debug, Default)]
pub struct Unknown {
    fields: Option<Box<Vec<u32>>>,
}

impl Unknown {
    pub const fn new() -> Unknown {
        Unknown { fields: None }
    }
}

#[derive(Debug, Default)]
pub struct Special {
    unknown: Unknown,
    cached_size: CachedSize,
}

impl Special {
    pub const fn new() -> Special {
        Special { unknown: Unknown::new(), cached_size: CachedSize::new() }
    }
    pub fn cached_size(&self) -> &CachedSize {
        &self.cached_size
    }
}

pub trait Message: Default + 'static {
    const NAME: &'static str;
    fn special(&self) -> &Special;
    fn size(&self) -> u32;
    fn default_instance() -> &'static Self;
    fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Default)]
pub struct Label {
    pub name: Option<String>,
    pub special: Special,
}

impl Label {
    /// A constant is a new one, with an atomic of its own, wherever it is named.
    pub const EMPTY: Label = Label { name: None, special: Special::new() };
}

impl Message for Label {
    const NAME: &'static str = "Label";
    fn special(&self) -> &Special {
        &self.special
    }
    fn size(&self) -> u32 {
        let n = self.name.as_ref().map_or(0, |n| n.len() as u32 + 2);
        self.special.cached_size().set(n);
        n
    }
    fn default_instance() -> &'static Label {
        static instance: Label = Label { name: None, special: Special::new() };
        &instance
    }
}

#[derive(Debug, Default)]
pub struct Metric {
    pub labels: Vec<Label>,
    pub nested: Vec<Metric>,
    pub value: Option<f64>,
    pub special: Special,
}

impl Message for Metric {
    const NAME: &'static str = "Metric";
    fn special(&self) -> &Special {
        &self.special
    }
    fn size(&self) -> u32 {
        let mut n = if self.value.is_some() { 9 } else { 0 };
        for l in &self.labels {
            n += l.size() + 2;
        }
        self.special.cached_size().set(n);
        n
    }
    fn default_instance() -> &'static Metric {
        static instance: Metric = Metric { labels: Vec::new(), nested: Vec::new(), value: None, special: Special::new() };
        &instance
    }
}

fn told<M: Message>(m: &M) -> String {
    let before = m.special().cached_size().get();
    let size = m.size();
    format!("{} {} {} {}", M::NAME, before, size, M::default_instance().special().cached_size().get())
}

fn main() {
    let label = Label { name: Some("host".into()), ..Label::new() };
    println!("{}", told(&label));
    println!("{}", told(&label));
    let metric = Metric { labels: vec![Label { name: Some("port".into()), ..Label::new() }, Label::new()], nested: vec![Metric::new()], value: Some(1.5), special: Special::new() };
    println!("{}", told(&metric));
    println!("{:?}", metric.value);
    println!("{}", metric.labels[1].special().cached_size().get());
    println!("{:?}", Label::default_instance());
    // The instance is one: what is written into its atomic is seen by the next that asks.
    Label::default_instance().special().cached_size().set(7);
    println!("{} {}", Label::default_instance().special().cached_size().get(), Metric::default_instance().special().cached_size().get());
    let (one, two) = (Label::EMPTY, Label::EMPTY);
    one.special().cached_size().set(5);
    println!("{} {}", one.special().cached_size().get(), two.special().cached_size().get());
    println!("{}", metric.nested[0].size() + metric.nested.len() as u32);
    println!("{}", Metric::default_instance().labels.len());
}
