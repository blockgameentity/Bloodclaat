// What a function moves out of a value while others of its parts have something to end too, as aws-smithy's `SdkError`
// gives its source and drops the response beside it: each part ends once, where it is then.
use std::fmt::Debug;

struct Noted(&'static str);
impl Drop for Noted { fn drop(&mut self) { println!("  end {}", self.0); } }
impl Debug for Noted { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.0) } }

struct Sending { source: Noted, raw: Noted, tries: u32 }
struct Service<E, R> { source: E, raw: R }
enum Failure<E, R> { Build(Noted), Sent(Sending), Service(Service<E, R>) }

impl<E, R> Failure<E, R> {
    fn into_source(self) -> Result<Noted, Self> {
        match self {
            Failure::Build(source) => Ok(source),
            Failure::Sent(context) => Ok(context.source),
            other => Err(other),
        }
    }
    fn map<F>(self, map: impl FnOnce(E) -> F) -> Failure<F, R> {
        match self {
            Failure::Service(context) => Failure::Service(Service { source: map(context.source), raw: context.raw }),
            Failure::Build(context) => Failure::Build(context),
            Failure::Sent(context) => Failure::Sent(context),
        }
    }
}

struct Parts { first: Option<Noted>, second: Option<Noted>, third: Option<Noted>, name: String }
struct Whole { first: Noted, third: Option<Noted>, name: String }
impl Parts {
    fn build(self) -> Result<Whole, String> {
        let name = self.name.clone();
        let first = self.first.ok_or_else(|| format!("{name}: no first"))?;
        println!("built {name}");
        Ok(Whole { first, third: self.third, name: self.name })
    }
}

fn told(failure: Failure<Noted, Noted>) -> &'static str {
    if let Failure::Build(n) = failure { println!("build {n:?}"); "build" } else { println!("other"); "other" }
}
fn made(sends: bool) -> Failure<Noted, Noted> { if sends { Failure::Sent(sent("made", "beside")) } else { Failure::Build(Noted("made")) } }
fn tested(sends: bool) {
    if let Failure::Build(n) = made(sends) { println!("build {n:?}"); } else { println!("not build"); }
    if let Failure::Sent(c) = made(sends) { println!("sent {:?}", c.source); }
    println!("after");
}
fn ready(poll: std::task::Poll<Noted>) -> bool { if let std::task::Poll::Ready(n) = poll { println!("ready {n:?}"); return true; } false }

fn sent(source: &'static str, raw: &'static str) -> Sending { Sending { source: Noted(source), raw: Noted(raw), tries: 2 } }
fn first_of(context: Sending, keep: bool) -> Option<Noted> {
    if keep { println!("{} {:?}", context.tries, context.raw); return Some(context.source); }
    None
}

// Parameters end after the locals, the last declared first, also where only one of them is taken apart.
fn both(a: Sending, b: Sending) -> (Noted, Noted) { let _local = Noted("local"); println!("both {} {}", a.tries, b.tries); (a.source, b.source) }
fn before(a: Sending, b: Noted, c: Noted, stop: bool) -> Option<Noted> {
    let _local = Noted("local");
    if stop { println!("stops {b:?}"); return None; }
    println!("goes on {c:?}");
    Some(a.source)
}
fn behind(a: Noted, b: Sending, mut n: Noted, last: u32) -> Noted { println!("{a:?} {last}"); n.0 = "changed"; b.tries.max(last); b.source }
fn arms(pair: (Sending, Sending), first: bool) -> Noted {
    match pair { (a, b) => { println!("pair"); if first { a.source } else { b.raw } } }
}

// A local with the name of a field does not hide the part that is read behind it.
fn hidden(context: Sending) -> (Noted, u32) { let tries = context.tries + 1; let raw = 5; println!("{raw} {tries} {:?}", context.raw); (context.source, context.tries) }

fn main() {
    println!("{:?}", hidden(sent("h1", "h2")));
    println!("{:?}", both(sent("a1", "a2"), sent("b1", "b2")));
    println!("{:?}", before(sent("a1", "a2"), Noted("b"), Noted("c"), true));
    println!("{:?}", before(sent("a1", "a2"), Noted("b"), Noted("c"), false));
    println!("{:?}", behind(Noted("a"), sent("b1", "b2"), Noted("n"), 3));
    println!("{:?}", arms((sent("a1", "a2"), sent("b1", "b2")), true));
    println!("{:?}", arms((sent("a1", "a2"), sent("b1", "b2")), false));
    let one: Failure<Noted, Noted> = Failure::Sent(sent("source", "raw"));
    if let Ok(source) = one.into_source() { println!("source {source:?}"); }
    let two: Failure<Noted, Noted> = Failure::Service(Service { source: Noted("inner"), raw: Noted("body") });
    let two = two.map(|e| { println!("mapping {e:?}"); 7u32 });
    if let Failure::Service(s) = &two { println!("{} {:?}", s.source, s.raw); }
    let two = two.into_source();
    println!("{}", two.is_err());
    let build: Failure<Noted, Noted> = Failure::Build(Noted("build"));
    let build = build.map(|_| 1u8).into_source();
    println!("{}", build.is_ok());
    let parts = Parts { first: Some(Noted("a")), second: Some(Noted("b")), third: Some(Noted("c")), name: "whole".to_string() };
    match parts.build() { Ok(w) => println!("{} {:?} {:?}", w.name, w.first, w.third), Err(e) => println!("{e}") }
    let parts = Parts { first: None, second: Some(Noted("d")), third: None, name: "part".to_string() };
    match parts.build() { Ok(w) => println!("{} {:?}", w.name, w.first), Err(e) => println!("{e}") }
    println!("{:?}", first_of(sent("kept", "read"), true));
    println!("{:?}", first_of(sent("lost", "too"), false));
    println!("{} {}", told(made(true)), told(made(false)));
    tested(true);
    tested(false);
    println!("{} {}", ready(std::task::Poll::Ready(Noted("polled"))), ready(std::task::Poll::Pending));
}
