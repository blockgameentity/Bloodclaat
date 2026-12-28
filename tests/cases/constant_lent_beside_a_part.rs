// A trait's method that lends a part of `self` or a constant, and its other methods that lend from that, as the metadata of an AWS error.
#[derive(Debug, Clone, Default)]
struct Metadata {
    code: Option<String>,
    message: Option<String>,
}

impl Metadata {
    fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }
    fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

const EMPTY: Metadata = Metadata { code: None, message: None };

trait Provide {
    fn meta(&self) -> &Metadata;
    fn code(&self) -> Option<&str> {
        self.meta().code()
    }
    fn message(&self) -> Option<&str> {
        self.meta().message()
    }
}

#[derive(Debug)]
struct NotFound {
    meta: Metadata,
}

impl Provide for NotFound {
    fn meta(&self) -> &Metadata {
        &self.meta
    }
}

#[derive(Debug)]
struct Context<E> {
    source: E,
    raw: u32,
}

#[derive(Debug)]
enum SdkError<E> {
    Built(String),
    Timeout(String),
    Service(Context<E>),
}

impl<E: Provide> Provide for SdkError<E> {
    fn meta(&self) -> &Metadata {
        match self {
            SdkError::Built(_) => &EMPTY,
            SdkError::Timeout(_) => &EMPTY,
            SdkError::Service(err) => err.source.meta(),
        }
    }
}

fn told<E: Provide>(e: &E) -> String {
    format!("{} / {}", e.code().unwrap_or("no code"), e.message().unwrap_or("no message"))
}

fn main() {
    let not_found = NotFound { meta: Metadata { code: Some("NoSuchKey".into()), message: None } };
    println!("{}", told(&not_found));
    let all = [SdkError::Built("b".into()), SdkError::Timeout("t".into()), SdkError::Service(Context { source: not_found, raw: 404 })];
    for e in &all {
        println!("{} {:?}", told(e), e.meta());
        if let SdkError::Service(c) = e {
            println!("{} {}", c.raw, matches!(e.code(), Some("NoSuchKey")));
        }
    }
}
