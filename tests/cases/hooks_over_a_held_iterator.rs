//! Hooks run in order over an iterator that a struct holds, each wrapped as it comes, as in the `Interceptors` of
//! aws-smithy-runtime: the last failure is kept and names who failed.
use std::sync::Arc;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug, Default)]
struct Context {
    request: Option<String>,
    seen: Vec<String>,
}

struct BeforeMut<'a> {
    inner: &'a mut Context,
}

impl<'a> From<&'a mut Context> for BeforeMut<'a> {
    fn from(inner: &'a mut Context) -> Self {
        BeforeMut { inner }
    }
}

impl<'a> BeforeMut<'a> {
    fn request_mut(&mut self) -> &mut String {
        self.inner.request.as_mut().expect("a request")
    }
    fn note(&mut self, who: &str) {
        self.inner.seen.push(who.to_string());
    }
}

struct BeforeRef<'a> {
    inner: &'a Context,
}

impl<'a> From<&'a Context> for BeforeRef<'a> {
    fn from(inner: &'a Context) -> Self {
        BeforeRef { inner }
    }
}

struct Bag {
    disabled: Vec<&'static str>,
    calls: u32,
}

trait Intercept: Send + Sync {
    fn name(&self) -> &'static str;
    fn modify(&self, ctx: &mut BeforeMut<'_>, bag: &mut Bag) -> Result<(), BoxError> {
        let _ = (ctx, bag);
        Ok(())
    }
    fn read(&self, ctx: &BeforeRef<'_>, bag: &mut Bag) -> Result<(), BoxError> {
        let _ = (ctx, bag);
        Ok(())
    }
}

struct Signs(u32, Arc<std::sync::Mutex<u32>>);

impl Intercept for Signs {
    fn name(&self) -> &'static str {
        "signs"
    }
    fn modify(&self, ctx: &mut BeforeMut<'_>, bag: &mut Bag) -> Result<(), BoxError> {
        bag.calls += self.0;
        *self.1.lock().unwrap() += 1;
        ctx.request_mut().push_str(" signed");
        ctx.note("signs");
        Ok(())
    }
}

struct Fails(String);

impl Intercept for Fails {
    fn name(&self) -> &'static str {
        "fails"
    }
    fn modify(&self, ctx: &mut BeforeMut<'_>, _: &mut Bag) -> Result<(), BoxError> {
        ctx.note(&self.0);
        Err(self.0.clone().into())
    }
    fn read(&self, ctx: &BeforeRef<'_>, bag: &mut Bag) -> Result<(), BoxError> {
        bag.calls += 100;
        println!("reads {:?}", ctx.inner.request);
        Err(format!("{} after {}", self.0, bag.calls).into())
    }
}

#[derive(Clone)]
struct Shared {
    interceptor: Arc<dyn Intercept>,
}

impl Shared {
    fn new<T: Intercept + 'static>(of: T) -> Self {
        Shared { interceptor: Arc::new(of) }
    }
    fn enabled(&self, bag: &Bag) -> bool {
        !bag.disabled.contains(&self.interceptor.name())
    }
}

impl Intercept for Shared {
    fn name(&self) -> &'static str {
        self.interceptor.name()
    }
    fn modify(&self, ctx: &mut BeforeMut<'_>, bag: &mut Bag) -> Result<(), BoxError> {
        self.interceptor.modify(ctx, bag)
    }
    fn read(&self, ctx: &BeforeRef<'_>, bag: &mut Bag) -> Result<(), BoxError> {
        self.interceptor.read(ctx, bag)
    }
}

#[derive(Clone)]
struct Tracked<T> {
    origin: &'static str,
    value: T,
}

struct Components {
    interceptors: Vec<Tracked<Shared>>,
}

impl Components {
    fn interceptors(&self) -> impl Iterator<Item = Shared> + '_ {
        self.interceptors.iter().map(|s| s.value.clone())
    }
}

struct Enabled(Shared);

impl Enabled {
    fn if_enabled(&self, bag: &Bag) -> Option<&dyn Intercept> {
        if self.0.enabled(bag) { Some(&self.0) } else { None }
    }
    fn innermost(&self, bag: &Bag) -> Option<&dyn Intercept> {
        if self.0.enabled(bag) { Some(self.0.interceptor.as_ref()) } else { None }
    }
}

struct Interceptors<I> {
    interceptors: I,
}

macro_rules! hook {
    (mut $name:ident) => {
        fn $name(self, ctx: &mut Context, bag: &mut Bag) -> Result<(), String> {
            let mut result: Result<(), (&str, BoxError)> = Ok(());
            let mut ctx = ctx.into();
            for interceptor in self.into_iter() {
                if let Some(interceptor) = interceptor.if_enabled(bag) {
                    if let Err(new_error) = interceptor.$name(&mut ctx, bag) {
                        if let Err(last_error) = result {
                            println!("{}::{}: {}", last_error.0, stringify!($name), last_error.1);
                        }
                        result = Err((interceptor.name(), new_error));
                    }
                }
            }
            result.map_err(|(name, err)| format!("{} {name}: {err}", stringify!($name)))
        }
    };
    (ref $name:ident) => {
        fn $name(self, ctx: &Context, bag: &mut Bag) -> Result<(), String> {
            let mut result: Result<(), (&str, BoxError)> = Ok(());
            let ctx = ctx.into();
            for interceptor in self.into_iter() {
                if let Some(interceptor) = interceptor.if_enabled(bag) {
                    if let Err(new_error) = interceptor.$name(&ctx, bag) {
                        if let Err(last_error) = result {
                            println!("{}::{}: {}", last_error.0, stringify!($name), last_error.1);
                        }
                        result = Err((interceptor.name(), new_error));
                    }
                }
            }
            result.map_err(|(name, err)| format!("{} {name}: {err}", stringify!($name)))
        }
    };
}

impl<I: Iterator<Item = Shared>> Interceptors<I> {
    fn new(interceptors: I) -> Self {
        Self { interceptors }
    }
    fn into_iter(self) -> impl Iterator<Item = Enabled> {
        self.interceptors.map(Enabled)
    }
    /// Leaves the loop early: what it did not reach ends all the same.
    fn first_enabled(self, bag: &Bag) -> Option<&'static str> {
        for interceptor in self.into_iter() {
            if let Some(found) = interceptor.innermost(bag) {
                return Some(found.name());
            }
        }
        None
    }
    hook!(mut modify);
    hook!(ref read);
}

fn main() {
    let signed = Arc::new(std::sync::Mutex::new(0u32));
    let interceptors = vec![
        Tracked { origin: "client", value: Shared::new(Signs(3, signed.clone())) },
        Tracked { origin: "client", value: Shared::new(Fails("first".to_string())) },
        Tracked { origin: "operation", value: Shared::new(Fails("second".to_string())) },
        Tracked { origin: "operation", value: Shared::new(Signs(4, signed.clone())) },
    ];
    println!("{:?}", interceptors.iter().map(|t| t.origin).collect::<Vec<_>>());
    let components = Components { interceptors };
    let mut ctx = Context { request: Some("GET /".to_string()), seen: vec![] };
    let mut bag = Bag { disabled: vec![], calls: 0 };
    println!("{:?}", Interceptors::new(components.interceptors()).modify(&mut ctx, &mut bag));
    println!("{:?}", Interceptors::new(components.interceptors()).read(&ctx, &mut bag));
    println!("{ctx:?} {}", bag.calls);
    bag.disabled.push("fails");
    println!("{:?}", Interceptors::new(components.interceptors()).modify(&mut ctx, &mut bag));
    println!("{ctx:?} {}", bag.calls);
    println!("{:?}", Interceptors::new(components.interceptors()).first_enabled(&bag));
    println!("{}", Arc::strong_count(&signed));
    drop(components);
    println!("{} {}", signed.lock().unwrap(), Arc::strong_count(&signed));
}
