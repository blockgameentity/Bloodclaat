// A dispatcher of counted `Arc<dyn ..>`, kept in a `static mut` and in a thread-local struct, as
// `tracing`'s is.

use std::cell::{Cell, RefCell};
use std::ptr::addr_of;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Weak};

trait Sink: Sync + Send {
    fn put(&self, text: &str) -> String;
}

struct Quiet;

impl Sink for Quiet {
    fn put(&self, _: &str) -> String {
        "nothing".to_string()
    }
}

struct Named {
    name: &'static str,

}

impl Sink for Named {
    fn put(&self, text: &str) -> String {
        format!("{} got {}", self.name, text)
    }
}

#[derive(Clone)]
enum Kind {
    Global(&'static dyn Sink),
    Scoped(Arc<dyn Sink>),
}

#[derive(Clone)]
struct Dispatch {
    kind: Kind,
}

impl Dispatch {
    fn put(&self, text: &str) -> String {
        match &self.kind {
            Kind::Global(sink) => sink.put(text),
            Kind::Scoped(sink) => sink.put(text),
        }
    }

    fn downgrade(&self) -> Option<Weak<dyn Sink>> {
        match &self.kind {
            Kind::Global(_) => None,
            Kind::Scoped(sink) => Some(Arc::downgrade(sink)),
        }
    }
}

struct State {
    default: RefCell<Option<Dispatch>>,
    can_enter: Cell<bool>,
}

thread_local! {
    static STATE: State = const { State { default: RefCell::new(None), can_enter: Cell::new(true) } };
}

static SET: AtomicUsize = AtomicUsize::new(0);
static mut LAST: Dispatch = Dispatch { kind: Kind::Global(&Quiet) };

/// The `Weak` of what was kept before, which keeping another ends.
fn keep(name: &'static str) -> Weak<dyn Sink> {
    let dispatch = named(name);
    let weak = dispatch.downgrade().unwrap();
    unsafe {
        LAST = dispatch;
    }
    weak
}
static mut CURRENT: Dispatch = Dispatch { kind: Kind::Global(&Quiet) };

fn set_global(dispatch: Dispatch) -> bool {
    if SET.compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return false;
    }
    let sink = match dispatch.kind {
        Kind::Global(sink) => sink,
        Kind::Scoped(sink) => unsafe { &*Arc::into_raw(sink) },
    };
    unsafe {
        CURRENT = Dispatch { kind: Kind::Global(sink) };
    }
    true
}

fn global() -> &'static Dispatch {
    unsafe { &*addr_of!(CURRENT) }
}

fn named(name: &'static str) -> Dispatch {
    Dispatch { kind: Kind::Scoped(Arc::new(Named { name })) }
}

fn emit(text: &str) -> String {
    STATE.with(|state| {
        if !state.can_enter.replace(false) {
            return "busy".to_string();
        }
        let said = match &*state.default.borrow() {
            Some(dispatch) => dispatch.put(text),
            None => global().put(text),
        };
        state.can_enter.set(true);
        said
    })
}

struct Guard(Option<Dispatch>);

fn set_default(dispatch: Dispatch) -> Guard {
    Guard(STATE.try_with(|state| state.default.replace(Some(dispatch))).ok().flatten())
}

impl Drop for Guard {
    fn drop(&mut self) {
        let previous = STATE.try_with(|state| state.default.replace(self.0.take()));
        drop(previous)
    }
}

pub fn run() -> String {
    let mut out = String::new();
    out += &format!("{}\n", emit("a"));
    let scoped = named("scoped");
    let weak = scoped.downgrade().unwrap();
    {
        let _guard = set_default(scoped.clone());
        out += &format!("{}\n", emit("b"));
        out += &format!("{}\n", scoped.put("c"));
    }
    out += &format!("{}\n", emit("d"));
    drop(scoped);
    out += &format!("{}\n", weak.upgrade().is_none());
    out += &format!("{}\n", set_global(named("global")));
    out += &format!("{}\n", emit("e"));
    out += &format!("{}\n", set_global(named("late")));
    out += &format!("{}\n", global().clone().put("f"));
    out += &format!("{}\n", emit("g"));
    let first = keep("first");
    out += &format!("{}\n", unsafe { (*addr_of!(LAST)).put("h") });
    let second = keep("second");
    out += &format!("{} {}\n", first.upgrade().is_none(), second.upgrade().is_none());
    out
}
