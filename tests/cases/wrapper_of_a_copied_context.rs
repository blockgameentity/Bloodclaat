// The hooks of a request, where the context and what wraps it are written once for each set of arguments: the wrapper
// is made by `ctx.into()`, changed by each hook in turn, and what it lends goes back to its owner.
use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

struct Seen(Arc<Mutex<Vec<usize>>>);
impl Debug for Seen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "seen {:?}", self.0.lock().unwrap()) }
}

#[derive(Debug)]
struct Context<I, O = u32> {
    input: Option<Vec<I>>,
    seen: Seen,
    output: Option<Result<O, String>>,
}
impl<I: Debug + Clone, O: Debug> Context<I, O> {
    fn new(input: Vec<I>) -> Self { Context { input: Some(input), seen: Seen(Arc::new(Mutex::new(vec![]))), output: None } }
    fn input_mut(&mut self) -> Option<&mut Vec<I>> { self.input.as_mut() }
    fn note(&self) { if let Some(i) = &self.input { self.seen.0.lock().unwrap().push(i.len()); } }
}

struct ContextMut<'a, I, O = u32> { inner: &'a mut Context<I, O> }
struct Phased<'a, I, O = u32> { inner: &'a mut Context<I, O>, _phase: PhantomData<O> }
macro_rules! from_context {
    ($name:ident { $($more:tt)* }) => {
        impl<'a, I, O> From<&'a mut Context<I, O>> for $name<'a, I, O> {
            fn from(inner: &'a mut Context<I, O>) -> Self { Self { inner, $($more)* } }
        }
    };
}
from_context!(ContextMut {});
from_context!(Phased { _phase: PhantomData });
impl<I: Debug + Clone, O: Debug> ContextMut<'_, I, O> {
    fn input_mut(&mut self) -> &mut Vec<I> { self.inner.input_mut().expect("`input_mut` wasn't set") }
    fn seen(&self) -> usize { self.inner.seen.0.lock().unwrap().len() }
}
impl<I: Debug + Clone, O: Debug> Phased<'_, I, O> {
    fn finish(&mut self, with: Result<O, String>) { self.inner.output = Some(with); }
}

trait Hook: Debug {
    fn before(&self, context: &mut ContextMut<'_, String>) -> Result<(), String>;
    fn after(&self, _context: &mut Phased<'_, String>) {}
}
#[derive(Debug)]
struct Adds(&'static str);
impl Hook for Adds {
    fn before(&self, context: &mut ContextMut<'_, String>) -> Result<(), String> {
        context.input_mut().push(self.0.to_string());
        context.inner.note();
        if context.seen() > 2 { return Err(format!("{} is one too many", self.0)); }
        Ok(())
    }
}
#[derive(Debug)]
struct Counts;
impl Hook for Counts {
    fn before(&self, context: &mut ContextMut<'_, String>) -> Result<(), String> {
        let input = context.input_mut();
        let n = input.len();
        input.push(n.to_string());
        Ok(())
    }
    fn after(&self, context: &mut Phased<'_, String>) { context.finish(Ok(7)); }
}

fn before(hooks: &[Arc<dyn Hook>], ctx: &mut Context<String>) -> Result<(), String> {
    let mut result = Ok(());
    let mut ctx = ctx.into();
    for hook in hooks {
        if let Err(e) = hook.before(&mut ctx) { result = Err(e); }
    }
    result
}

fn after(hooks: &[Arc<dyn Hook>], ctx: &mut Context<String>) {
    let mut ctx: Phased<'_, _> = ctx.into();
    for hook in hooks { hook.after(&mut ctx); }
}

fn main() {
    let hooks: Vec<Arc<dyn Hook>> = vec![Arc::new(Adds("a")), Arc::new(Counts), Arc::new(Adds("b"))];
    let mut ctx = Context::new(vec!["in".to_string()]);
    println!("{:?} {:?}", before(&hooks, &mut ctx), ctx.input);
    println!("{:?} {:?}", before(&hooks, &mut ctx), ctx.input);
    after(&hooks, &mut ctx);
    println!("{:?} {:?}", ctx.output, ctx);
    let mut other: Context<u8, bool> = Context::new(vec![4]);
    let mut wrapped = ContextMut::from(&mut other);
    wrapped.input_mut().push(5);
    println!("{}", wrapped.seen());
    let mut phased = Phased::from(&mut other);
    phased.finish(Err("no".to_string()));
    println!("{:?} {:?}", other.input, other.output);
}
