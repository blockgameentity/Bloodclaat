// `into_shared` of a blanket impl on a value with a `Drop`, as aws-smithy-runtime-api makes its shared interceptors and
// resolvers: the shared value ends it once, with its last holder, and one shared already is not shared again.
use std::any::{Any, TypeId};
use std::sync::Arc;

pub trait FromUnshared<Unshared> {
    fn from_unshared(value: Unshared) -> Self;
}

pub trait IntoShared<Shared> {
    fn into_shared(self) -> Shared;
}

impl<Unshared, Shared> IntoShared<Shared> for Unshared
where
    Shared: FromUnshared<Unshared>,
{
    fn into_shared(self) -> Shared {
        FromUnshared::from_unshared(self)
    }
}

pub fn maybe_shared<Shared, MaybeShared, F>(value: MaybeShared, ctor: F) -> Shared
where
    Shared: 'static,
    MaybeShared: IntoShared<Shared> + 'static,
    F: FnOnce(MaybeShared) -> Shared,
{
    if TypeId::of::<MaybeShared>() == TypeId::of::<Shared>() {
        let mut placeholder = Some(value);
        let value: Shared = (&mut placeholder as &mut dyn Any)
            .downcast_mut::<Option<Shared>>()
            .expect("type checked above")
            .take()
            .expect("set to Some above");
        value
    } else {
        (ctor)(value)
    }
}

pub trait TimeSource {
    fn now(&self) -> u64;
}

#[derive(Clone)]
pub struct SharedTimeSource(Arc<dyn TimeSource>);

impl SharedTimeSource {
    fn new(source: impl TimeSource + 'static) -> Self {
        Self(Arc::new(source))
    }
}

impl TimeSource for SharedTimeSource {
    fn now(&self) -> u64 {
        self.0.now()
    }
}

impl<T: TimeSource + 'static> FromUnshared<T> for SharedTimeSource {
    fn from_unshared(value: T) -> Self {
        maybe_shared(value, SharedTimeSource::new)
    }
}

struct Fixed(u64);

impl TimeSource for Fixed {
    fn now(&self) -> u64 {
        self.0
    }
}

struct Doubled {
    of: SharedTimeSource,
}

impl TimeSource for Doubled {
    fn now(&self) -> u64 {
        self.of.now() * 2
    }
}

#[derive(Default)]
pub struct Builder {
    source: Option<SharedTimeSource>,
}

impl Builder {
    pub fn set(&mut self, source: Option<SharedTimeSource>) -> &mut Self {
        self.source = source;
        self
    }
    pub fn with(mut self, source: Option<impl TimeSource + 'static>) -> Self {
        self.set(source.map(IntoShared::into_shared));
        self
    }
    fn now(&self) -> Option<u64> {
        self.source.as_ref().map(|s| s.now())
    }
}

fn shared_of<T: TimeSource + 'static>(source: T) -> SharedTimeSource {
    source.into_shared()
}

struct Loud(u64);

impl TimeSource for Loud {
    fn now(&self) -> u64 {
        self.0
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("{} goes", self.0);
    }
}

fn main() {
    let first = Builder::default().with(Some(Loud(4)));
    println!("{:?}", first.now());
    let shared: SharedTimeSource = Loud(5).into_shared();
    let second = Builder::default().with(Some(shared.clone()));
    drop(shared);
    println!("{:?}", second.now());
    drop(second);
    println!("{:?}", first.now());
    drop(first);
    let third = Builder::default().with(Some(Doubled { of: shared_of(shared_of(Loud(6))) }));
    println!("{:?}", third.now());
    let fixed = Builder::default().with(Some(Fixed(7)));
    println!("{:?}", fixed.now());
}
