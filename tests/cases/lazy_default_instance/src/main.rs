//! The default instance of a message kept in a static of a type of its own over a `OnceCell`, made at the first call
//! by a function given by name, and lent where a field is not set.
//@ gaps-in: once_cell
use std::collections::HashMap;
use std::ops::Deref;
use once_cell::sync::OnceCell;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Lazy<T> {
    cell: OnceCell<T>,
}

impl<T> Lazy<T> {
    const fn new() -> Lazy<T> {
        Lazy { cell: OnceCell::new() }
    }
    fn get(&self, f: impl FnOnce() -> T) -> &T {
        self.cell.get_or_init(f)
    }
}

#[derive(Debug, Default)]
struct Cached(AtomicUsize);

impl Cached {
    const fn new() -> Cached {
        Cached(AtomicUsize::new(0))
    }
    fn add(&self, n: usize) {
        self.0.fetch_add(n, Ordering::Relaxed);
    }
}

impl PartialEq for Cached {
    fn eq(&self, _: &Cached) -> bool {
        true
    }
}

trait Message: Default + 'static {
    fn new() -> Self;
    fn default_instance() -> &'static Self;
}

#[derive(Debug, Default, PartialEq)]
struct Fields {
    fields: HashMap<String, u32>,
    cached: Cached,
}

impl Fields {
    fn cached(&self) -> &Cached {
        &self.cached
    }
}

#[derive(Debug, Default, PartialEq)]
struct Options {
    name: Option<String>,
    packed: bool,
    cached: Cached,
}

impl Message for Fields {
    fn new() -> Fields {
        println!("fields made");
        Fields::default()
    }
    fn default_instance() -> &'static Fields {
        static INSTANCE: Lazy<Fields> = Lazy::new();
        INSTANCE.get(Fields::new)
    }
}

impl Message for Options {
    fn new() -> Options {
        Options::default()
    }
    fn default_instance() -> &'static Options {
        static INSTANCE: Options = Options { name: None, packed: false, cached: Cached::new() };
        &INSTANCE
    }
}

impl<'a> Default for &'a Fields {
    fn default() -> &'a Fields {
        <Fields as Message>::default_instance()
    }
}

#[derive(Debug, Default)]
struct Field<T>(Option<Box<T>>);

impl<T> Field<T> {
    fn some(value: T) -> Field<T> {
        Field(Some(Box::new(value)))
    }
    fn as_ref(&self) -> Option<&T> {
        self.0.as_ref().map(|v| &**v)
    }
}

impl<T: Message> Field<T> {
    fn get_or_default(&self) -> &T {
        self.as_ref().unwrap_or_else(|| T::default_instance())
    }
}

impl<T: Message> Deref for Field<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.get_or_default()
    }
}

struct Outer {
    fields: Field<Fields>,
    options: Field<Options>,
}

fn show(o: &Outer) {
    let (fields, options) = (o.fields.get_or_default(), o.options.get_or_default());
    fields.cached().add(1);
    options.cached.add(2);
    println!("{} {}", o.fields.fields.len(), o.options.packed);
    println!("{} {:?}", o.fields.get_or_default().fields.len(), o.options.get_or_default());
}

fn main() {
    show(&Outer { fields: Field(None), options: Field(None) });
    show(&Outer { fields: Field(None), options: Field(None) });
    let full = Fields { fields: HashMap::from([("a".to_string(), 3)]), cached: Cached::default() };
    let options = Options { name: Some("n".to_string()), packed: true, cached: Cached::default() };
    show(&Outer { fields: Field::some(full), options: Field::some(options) });
    let empty: &Fields = Default::default();
    println!("{:?} {}", empty, *empty == Fields::default());
}
