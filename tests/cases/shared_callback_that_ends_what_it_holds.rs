// An `Arc<dyn Fn()>` in a struct and its builder, as the `poison_fn` of aws-smithy-runtime-api's ConnectionMetadata,
// where a callback of that signature holds a value with a `Drop`: its last holder ends it.
use std::fmt;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Metadata {
    pub is_proxied: bool,
    pub remote: Option<String>,
    poison_fn: Arc<dyn Fn() + Send + Sync>,
}

impl Metadata {
    pub fn poison(&self) {
        (self.poison_fn)()
    }
    pub fn builder() -> Builder {
        Builder::default()
    }
}

impl fmt::Debug for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Metadata").field("is_proxied", &self.is_proxied).field("remote", &self.remote).finish()
    }
}

#[derive(Default)]
pub struct Builder {
    is_proxied: Option<bool>,
    poison_fn: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Builder {
    pub fn proxied(mut self, proxied: bool) -> Self {
        self.is_proxied = Some(proxied);
        self
    }
    pub fn poison_fn(mut self, poison_fn: impl Fn() + Send + Sync + 'static) -> Self {
        self.set_poison_fn(Some(poison_fn));
        self
    }
    pub fn set_poison_fn(&mut self, poison_fn: Option<impl Fn() + Send + Sync + 'static>) -> &mut Self {
        self.poison_fn = poison_fn.map(|poison_fn| Arc::new(poison_fn) as Arc<dyn Fn() + Send + Sync>);
        self
    }
    pub fn build(self) -> Metadata {
        Metadata {
            is_proxied: self.is_proxied.unwrap_or_default(),
            remote: None,
            poison_fn: self.poison_fn.expect("poison_fn should be set"),
        }
    }
}

type LoaderFn = dyn Fn() -> Option<Metadata> + Send + Sync;

#[derive(Clone, Default)]
pub struct Capture {
    loader: Arc<Mutex<Option<Box<LoaderFn>>>>,
}

impl Capture {
    pub fn get(&self) -> Option<Metadata> {
        match self.loader.lock().unwrap().as_ref() {
            Some(loader) => loader(),
            None => None,
        }
    }
    pub fn set<F: Fn() -> Option<Metadata> + Send + Sync + 'static>(&self, f: F) {
        *self.loader.lock().unwrap() = Some(Box::new(f));
    }
}

// Another callback of the same signature, whose captured value says when it goes.
struct Noisy(&'static str);

impl Noisy {
    fn say(&self) {
        println!("{} called", self.0);
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("{} goes", self.0);
    }
}

struct Hook {
    call: Box<dyn Fn()>,
}

fn hook(name: &'static str) -> Hook {
    let noisy = Noisy(name);
    Hook { call: Box::new(move || noisy.say()) }
}

fn main() {
    let hooks = vec![hook("first"), hook("second")];
    for h in &hooks {
        (h.call)();
    }
    drop(hooks);
    let capture = Capture::default();
    if let Some(found) = capture.get() {
        found.poison();
        println!("{found:?}");
    }
    let builder = Metadata::builder().proxied(true);
    println!("{:?} {}", builder.is_proxied, builder.poison_fn.is_none());
    let noisy = Noisy("shared");
    let made = builder.poison_fn(move || noisy.say()).build();
    let other = made.clone();
    made.poison();
    drop(made);
    println!("one left {}", other.is_proxied);
    let kept = Capture::default();
    kept.set(move || Some(other.clone()));
    for _ in 0..2 {
        kept.get().unwrap().poison();
    }
    drop(kept);
    let noisy = Noisy("unbuilt");
    let unbuilt = Metadata::builder().poison_fn(move || noisy.say());
    println!("{}", unbuilt.poison_fn.is_some());
    drop(unbuilt);
    println!("done");
}
