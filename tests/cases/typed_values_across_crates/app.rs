// A value found by its type through the wrappers of two other crates answers a copy at each step, also where
// a closure of a generic block ends in the call: head and body of every copy say so.
use held::{Context, Error, Failed, Response};
use std::fmt::Debug;
use std::marker::PhantomData;

trait Coded {
    fn code(&self) -> Option<&str>;
}
#[derive(Debug)]
enum GetError {
    Missing(String),
    Other,
}
impl Coded for GetError {
    fn code(&self) -> Option<&str> {
        match self {
            GetError::Missing(s) => Some(s),
            GetError::Other => None,
        }
    }
}
#[derive(Debug)]
struct PutError {
    code: Option<String>,
}
impl Coded for PutError {
    fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }
}

#[derive(Clone, Copy, Debug)]
struct Skew(i64);
#[derive(Clone, Copy, Debug)]
struct ResponseSkew(Skew);
struct SkewOf<E>(PhantomData<E>);
trait Classify {
    fn classify(&self, ctx: &Context) -> String;
}
impl<E: Debug + Coded + Send + Sync + 'static> Classify for SkewOf<E> {
    fn classify(&self, ctx: &Context) -> String {
        let Some(skew) = ctx.response().and_then(|r| r.extension::<ResponseSkew>()) else {
            return "no skew".to_string();
        };
        if skew.0.0.abs() <= 4 {
            return format!("small {}", skew.0.0);
        }
        let code = match ctx.output_or_error() {
            Some(Err(err)) => Failed::as_operation_error(err)
                .and_then(|err| err.downcast_ref::<E>())
                .and_then(|err| err.code()),
            _ => return "fine".to_string(),
        };
        match code {
            Some(c) if c == "Slow" => "slow".to_string(),
            Some(c) => c.to_string(),
            None => "no code".to_string(),
        }
    }
}

fn with(skew: i64) -> Option<Response> {
    let mut r = Response::default();
    r.add_extension(ResponseSkew(Skew(skew)));
    Some(r)
}
fn failed(e: Error) -> Option<Result<u32, Failed>> {
    Some(Err(Failed { err: Some(e) }))
}

fn main() {
    let all = [
        Context { response: None, out: None },
        Context { response: Some(Response::default()), out: Some(Ok(1)) },
        Context { response: with(-9), out: Some(Ok(1)) },
        Context { response: with(2), out: failed(Error::erase(GetError::Other)) },
        Context { response: with(9), out: failed(Error::erase(GetError::Other)) },
        Context { response: with(9), out: failed(Error::erase(GetError::Missing("Slow".to_string()))) },
        Context { response: with(9), out: failed(Error::erase(PutError { code: Some("Gone".to_string()) })) },
        Context { response: with(9), out: Some(Err(Failed { err: None })) },
    ];
    let skewed: [Box<dyn Classify>; 2] = [Box::new(SkewOf::<GetError>(PhantomData)), Box::new(SkewOf::<PutError>(PhantomData))];
    for c in &all {
        println!("{}", skewed.iter().map(|s| s.classify(c)).collect::<Vec<_>>().join(", "));
    }
}
