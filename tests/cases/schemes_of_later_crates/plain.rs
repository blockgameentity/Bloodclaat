use api::{Info, Scheme, Sign, Told};

#[derive(Debug, Default)]
pub struct Plain;

impl Sign for Plain {
    fn sign(&self, text: &str) -> String {
        text.to_string()
    }
}

#[derive(Default)]
pub struct NoScheme {
    signer: Plain,
}

impl Scheme for NoScheme {
    fn id(&self) -> &str {
        "none"
    }
    fn signer(&self) -> &dyn Sign {
        &self.signer
    }
}

/// A scheme that nothing asks for, whose signer keeps a count: what it lends is no copy, and says nothing of the others.
#[derive(Debug, Default)]
pub struct Counter {
    seen: std::sync::atomic::AtomicU32,
}

impl Sign for Counter {
    fn sign(&self, text: &str) -> String {
        format!("{text}{}", self.seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
}

pub struct CountScheme {
    pub signer: Counter,
}

impl Scheme for CountScheme {
    fn id(&self) -> &str {
        "count"
    }
    fn signer(&self) -> &dyn Sign {
        &self.signer
    }
}

/// One that only panics.
pub struct FakeScheme;

impl Scheme for FakeScheme {
    fn id(&self) -> &str {
        "fake"
    }
    fn signer(&self) -> &dyn Sign {
        unreachable!("nothing is signed here")
    }
}

const EMPTY: Info = Info { code: None };

pub enum Failure {
    Service(Info),
    Timeout,
}

impl Told for Failure {
    fn info(&self) -> &Info {
        match self {
            Failure::Service(info) => info,
            Failure::Timeout => &EMPTY,
        }
    }
}
