//! An event handed on to a handler that is generic over the state it is given behind `&mut`, as
//! `delegate_dispatch!` writes it: whoever takes the event ends it.
use std::cell::RefCell;

thread_local!(static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn log(s: String) {
    LOG.with(|l| l.borrow_mut().push(s));
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        log(format!("end {}", self.0));
    }
}

struct Surface {
    held: Noisy,
}

trait Handler<I, S> {
    fn event(state: &mut S, proxy: &I, event: Noisy);
}

trait Counts {
    fn count(&mut self, by: u32);
}

struct Delegate;

impl<D: Counts> Handler<Surface, D> for Delegate {
    fn event(state: &mut D, proxy: &Surface, event: Noisy) {
        state.count(event.0 + proxy.held.0);
        log(format!("handled {}", event.0));
    }
}

struct App {
    total: u32,
}

impl Counts for App {
    fn count(&mut self, by: u32) {
        self.total += by;
    }
}

impl Handler<Surface, App> for App {
    fn event(state: &mut App, proxy: &Surface, event: Noisy) {
        <Delegate as Handler<Surface, App>>::event(state, proxy, event);
        log("delegated".to_string());
    }
}

fn dispatch<H: Handler<Surface, App>>(app: &mut App, on: &Surface, n: u32) {
    H::event(app, on, Noisy(n));
}

pub fn run() -> String {
    let mut app = App { total: 0 };
    {
        let on = Surface { held: Noisy(100) };
        dispatch::<App>(&mut app, &on, 1);
        dispatch::<Delegate>(&mut app, &on, 2);
    }
    log(format!("total {}", app.total));
    LOG.with(|l| l.borrow().join("\n"))
}

/// Another handler's block, generic over what it takes by value: no call for `App` reaches it.
struct Ignores<I>(std::marker::PhantomData<I>);

impl<I, D> Handler<I, D> for Ignores<I> {
    fn event(_: &mut D, _: &I, _: Noisy) {
        unreachable!()
    }
}
