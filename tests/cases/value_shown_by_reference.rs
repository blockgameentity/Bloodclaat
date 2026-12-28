// A field of a log line, as tracing's `response = ?response` writes it: `debug(&response)` is a struct around the reference, lent as
// a `dyn`. And the last arm of a match on an enum that may get more variants, where every variant is named before it.
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

trait Field { fn tell(&self) -> String; }
struct Shown<T>(T);
fn shown<T: Debug>(t: T) -> Shown<T> { Shown(t) }
impl<T: Debug> Field for Shown<T> { fn tell(&self) -> String { format!("{:?}", self.0) } }
fn line(fields: &[Option<&dyn Field>]) -> String {
    let told: Vec<String> = fields.iter().flatten().map(|f| f.tell()).collect();
    told.join(", ")
}

struct Extra(Box<dyn Fn(u32) -> u32 + Send + Sync>);
struct Response { status: u16, body: Arc<Mutex<Vec<u8>>>, extra: Extra }
impl Debug for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Response({}, {})", self.status, (self.extra.0)(1))
    }
}
fn log(response: &Response, tries: u32) -> String { line(&[Some(&shown(tries)), None, Some(&shown(&response))]) }
fn log_lent(response: &Response) -> String { line(&[Some(&shown(response))]) }

#[derive(Debug)]
#[non_exhaustive]
enum Reason { Failed { kind: u8, after: Option<u32> } }
#[derive(Debug)]
#[non_exhaustive]
enum Action { Nothing, Again(Reason), Never }
#[allow(unreachable_patterns)]
fn wait(action: &Action) -> Result<u32, String> {
    match action {
        Action::Again(Reason::Failed { kind, after }) => Ok(after.unwrap_or(*kind as u32)),
        Action::Never | Action::Nothing => Err(format!("{action:?}")),
        _ => unreachable!("Action is non-exhaustive"),
    }
}

// What a call answered or failed with, lent out of the one that keeps both.
struct Context { done: Option<Result<String, Reason>> }
struct Final<'a> { inner: &'a Context }
impl Final<'_> { fn done(&self) -> Option<Result<&String, &Reason>> { self.inner.done.as_ref().map(|r| r.as_ref()) } }

fn main() {
    for done in [None, Some(Ok("yes".to_string())), Some(Err(Reason::Failed { kind: 1, after: None }))] {
        let context = Context { done };
        println!("{:?}", Final { inner: &context }.done());
    }
    let response = Response { status: 200, body: Arc::new(Mutex::new(vec![1])), extra: Extra(Box::new(|n| n + 1)) };
    println!("{}", log(&response, 3));
    response.body.lock().unwrap().push(2);
    println!("{} {} {:?}", log(&response, 4), log_lent(&response), response.body.lock().unwrap());
    for action in [Action::Nothing, Action::Again(Reason::Failed { kind: 3, after: None }), Action::Again(Reason::Failed { kind: 3, after: Some(9) }), Action::Never] {
        println!("{:?}", wait(&action));
    }
}
