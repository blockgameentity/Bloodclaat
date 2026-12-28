// A struct over a type parameter that keeps a reference to what made it: from a trait's method over
// `Self`, from a function that keeps it in an Option, and from a method of a generic type itself.
use std::fmt;

struct FieldMap<'a, T>(&'a T);

trait AsMap: Sized {
    fn field_map(&self) -> FieldMap<'_, Self> {
        FieldMap(self)
    }
}

struct Event<'a> {
    fields: Vec<&'a str>,
}

struct Record {
    names: Vec<String>,
}

impl<'a> AsMap for Event<'a> {}
impl AsMap for Record {}

impl fmt::Display for FieldMap<'_, Event<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.fields.join("+"))
    }
}

impl fmt::Display for FieldMap<'_, Record> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.names.len())
    }
}

#[derive(Clone, Copy, PartialEq)]
struct FilterId(u64);

impl FilterId {
    const fn none() -> Self {
        FilterId(0)
    }
}

trait Lookup {
    type Data;
    fn data(&self, id: usize) -> Option<Self::Data>;
    fn span(&self, id: usize) -> Option<SpanRef<'_, Self>>
    where
        Self: Sized,
    {
        let data = self.data(id)?;
        Some(SpanRef { registry: self, data, filter: FilterId::none() })
    }
}

struct SpanRef<'a, R: Lookup> {
    registry: &'a R,
    data: R::Data,
    filter: FilterId,
}

impl<R: Lookup> SpanRef<'_, R> {
    fn again(&self, id: usize) -> Option<R::Data> {
        self.registry.data(id)
    }
}

struct Registry {
    spans: Vec<String>,
}

impl Lookup for Registry {
    type Data = usize;
    fn data(&self, id: usize) -> Option<usize> {
        self.spans.get(id).map(|s| s.len())
    }
}

struct Layered<L, S> {
    layer: L,
    inner: S,
}

impl<L, S: Lookup> Lookup for Layered<L, S> {
    type Data = S::Data;
    fn data(&self, id: usize) -> Option<S::Data> {
        self.inner.data(id)
    }
}

struct Context<'a, S> {
    subscriber: Option<&'a S>,
    filter: FilterId,
}

impl<'a, S: Lookup> Context<'a, S> {
    fn new(subscriber: &'a S) -> Self {
        Self { subscriber: Some(subscriber), filter: FilterId::none() }
    }
    fn data(&self, id: usize) -> Option<S::Data> {
        self.subscriber?.data(id)
    }
}

impl<L, S: Lookup> Layered<L, S> {
    fn ctx(&self) -> Context<'_, S> {
        Context::new(&self.inner)
    }
}

fn main() {
    let words = String::from("one two");
    let e = Event { fields: words.split(' ').collect() };
    println!("{} {}", e.field_map(), Record { names: vec!["n".to_string()] }.field_map());
    let l = Layered { layer: 3u8, inner: Registry { spans: vec!["ab".to_string(), "cde".to_string()] } };
    if let Some(s) = l.span(1) {
        println!("{} {:?} {:?} {}", s.data, s.again(0), s.again(7), s.filter == FilterId::none());
    }
    println!("{}", l.span(2).is_none());
    let c = l.ctx();
    println!("{:?} {:?} {} {}", c.data(0), c.data(4), c.filter.0, l.layer);
}
