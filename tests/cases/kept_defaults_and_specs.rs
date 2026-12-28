// Shapes of aws-smithy-runtime: a default moved into the closure that builds a plugin, a part of a configuration that is
// kept by its type and answered as a copy, and a call whose error type has no value.
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::convert::Infallible;
use std::marker::PhantomData;
use std::sync::Arc;

trait Sleep: Send + Sync { fn nap(&self, ms: u32) -> u32; }
struct Short; struct Long { by: u32 }
impl Sleep for Short { fn nap(&self, ms: u32) -> u32 { ms } }
impl Sleep for Long { fn nap(&self, ms: u32) -> u32 { ms * self.by } }
#[derive(Clone)]
struct Shared(Arc<dyn Sleep>);
#[derive(Default, Clone)]
struct Parts { sleep: Option<Shared>, name: Option<String> }
impl Parts {
    fn with_sleep(mut self, sleep: Option<Shared>) -> Self { self.sleep = sleep; self }
    fn with_name(mut self, name: Option<String>) -> Self { self.name = name; self }
}
struct Plugin { name: &'static str, parts: Parts }
fn plugin<F>(name: &'static str, build: F) -> Plugin where F: FnOnce(Parts) -> Parts { Plugin { name, parts: build(Parts::default()) } }
fn default_sleep(kind: u32) -> Option<Shared> { match kind { 0 => None, 1 => Some(Shared(Arc::new(Short))), n => Some(Shared(Arc::new(Long { by: n }))) } }
fn sleep_plugin(kind: u32) -> Option<Plugin> { default_sleep(kind).map(|default| plugin("sleep", |parts| parts.with_sleep(Some(default)))) }
fn name_plugin(name: &str) -> Option<Plugin> {
    let given = if name.is_empty() { None } else { Some(name.to_string()) };
    given.map(|default| plugin("name", |parts| parts.with_name(Some(default))))
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Spec { major: u32, note: String }
impl Spec { fn is_at_least(&self, major: u32) -> bool { self.major >= major } }
#[derive(Debug)]
struct Retry { spec: Option<Spec>, tries: u32 }
impl Retry { fn spec(&self) -> Option<&Spec> { self.spec.as_ref() } }
#[derive(Default)]
struct Bag { kept: HashMap<TypeId, Box<dyn Any + Send + Sync>> }
impl Bag {
    fn store<T: Any + Send + Sync>(&mut self, value: T) { self.kept.insert(TypeId::of::<T>(), Box::new(value)); }
    fn load<T: Kept>(&self) -> <T::Way as Way>::Answer<'_> { self.found::<T::Way>() }
    fn found<W: Way>(&self) -> W::Answer<'_> { W::take(self) }
}
// How a part is kept says what a call for it answers.
trait Way { type Answer<'a>; fn take(bag: &Bag) -> Self::Answer<'_>; }
trait Kept: Any + Send + Sync { type Way: Way; }
struct Replaced<U>(PhantomData<U>);
impl<U: Any + Send + Sync> Way for Replaced<U> {
    type Answer<'a> = Option<&'a U>;
    fn take(bag: &Bag) -> Option<&U> { bag.kept.get(&TypeId::of::<U>()).and_then(|v| v.downcast_ref()) }
}
impl Kept for Retry { type Way = Replaced<Retry>; }
fn newest(bag: &Bag) -> bool { bag.load::<Retry>().and_then(|r| r.spec()).is_some_and(|s| s.is_at_least(2)) }
fn tries(retry: Option<&Retry>, more: u32) -> u32 { retry.map_or(0, |r| r.tries) + more }
// An answer that is a copy, kept in a local and lent on.
fn lent_on(bag: &Bag) -> u32 { let retry = bag.load::<Retry>(); let more = if retry.is_some() { 10 } else { 20 }; tries(retry, more) }
fn noted(bag: &Bag) -> String { bag.load::<Retry>().and_then(|r| r.spec()).map(|s| s.note.clone()).unwrap_or_default() }

enum Failed<E> { Early(String), Told(E) }
fn invoke<E>(input: u32) -> Result<u32, Failed<E>> { if input == 0 { Err(Failed::Early("nothing".to_string())) } else { Ok(input * 2) } }
fn call(input: u32) -> Result<u32, Failed<Infallible>> {
    let doubled = invoke::<Infallible>(input).map_err(|e| match e { Failed::Early(s) => Failed::Early(s + "!"), Failed::Told(never) => match never {} })?;
    Ok(doubled + 1)
}

fn main() {
    for kind in 0..3 {
        match sleep_plugin(kind) { Some(p) => println!("{} {:?}", p.name, p.parts.sleep.map(|s| s.0.nap(5))), None => println!("none") }
    }
    for name in ["", "ann"] { match name_plugin(name) { Some(p) => println!("{} {:?}", p.name, p.parts.name), None => println!("none") } }
    let mut bag = Bag::default();
    println!("{} {:?} {}", newest(&bag), noted(&bag), lent_on(&bag));
    for major in [1, 2] {
        bag.store(Retry { spec: Some(Spec { major, note: format!("spec {major}") }), tries: major });
        println!("{} {:?} {}", newest(&bag), noted(&bag), bag.load::<Retry>().map_or(0, |r| r.tries));
    }
    for input in [0, 4] { match call(input) { Ok(n) => println!("{n}"), Err(Failed::Early(s)) => println!("{s}"), Err(Failed::Told(_)) => println!("told") } }
}
