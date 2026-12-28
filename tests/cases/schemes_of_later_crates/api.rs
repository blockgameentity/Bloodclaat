// Traits whose own crate has no implementation that says how a method answers: only the crates after it do, and the
// trait and the shared scheme here have to answer as they do.
use std::fmt::Debug;
use std::sync::Arc;

pub trait Sign: Debug {
    fn sign(&self, text: &str) -> String;
}

pub trait Scheme {
    fn id(&self) -> &str;
    fn signer(&self) -> &dyn Sign;
}

#[derive(Clone)]
pub struct Shared(Arc<dyn Scheme>);

impl Shared {
    pub fn new(scheme: impl Scheme + 'static) -> Self {
        Shared(Arc::new(scheme))
    }
}

impl Scheme for Shared {
    fn id(&self) -> &str {
        self.0.id()
    }
    fn signer(&self) -> &dyn Sign {
        self.0.signer()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Info {
    pub code: Option<String>,
}

pub trait Told {
    fn info(&self) -> &Info;
}

pub fn code_of(t: &dyn Told) -> &str {
    t.info().code.as_deref().unwrap_or("none")
}
