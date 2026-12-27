// The conversion traits and a builder of aws-smithy-runtime-api, which another crate has its own shared type and values for.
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
    pub fn new(source: impl TimeSource + 'static) -> Self {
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
    pub fn now(&self) -> Option<u64> {
        self.source.as_ref().map(|s| s.now())
    }
}
