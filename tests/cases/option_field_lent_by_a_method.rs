// `fn request_mut(&mut self) -> Option<&mut Request> { self.request.as_mut() }`, as the interceptor context of
// aws-smithy has them, and a wrapper that lends what is in it: what is written through it stays.
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
struct Body { bytes: Vec<u8>, ended: Option<Arc<Mutex<Vec<String>>>> }
impl Drop for Body {
    fn drop(&mut self) {
        if let Some(log) = &self.ended { log.lock().unwrap().push(format!("end of {:?}", self.bytes)); }
    }
}

#[derive(Debug, Default)]
struct Request { uri: String, headers: Vec<(String, String)>, body: Body }
impl Request {
    fn headers_mut(&mut self) -> &mut Vec<(String, String)> { &mut self.headers }
    fn body_mut(&mut self) -> &mut Body { &mut self.body }
    fn set_uri(&mut self, uri: &str) -> Result<(), String> {
        if uri.is_empty() { return Err("empty".to_string()); }
        self.uri = uri.to_string();
        Ok(())
    }
}

#[derive(Debug)]
struct Context<I> { input: Option<I>, request: Option<Request>, tries: Option<u32> }
impl<I: Debug> Context<I> {
    fn request_mut(&mut self) -> Option<&mut Request> { self.request.as_mut() }
    fn tries_mut(&mut self) -> Option<&mut u32> { self.tries.as_mut() }
    fn input_mut(&mut self) -> Option<&mut I> { self.input.as_mut() }
}

struct BeforeTransmit<'a, I> { inner: &'a mut Context<I> }
impl<'a, I> From<&'a mut Context<I>> for BeforeTransmit<'a, I> {
    fn from(inner: &'a mut Context<I>) -> Self { Self { inner } }
}
impl<I: Debug> BeforeTransmit<'_, I> {
    fn request_mut(&mut self) -> &mut Request { self.inner.request_mut().expect("`request_mut` wasn't set") }
}

trait Intercept {
    fn modify(&self, context: &mut BeforeTransmit<'_, String>) -> Result<(), String>;
}
struct Marks(&'static str);
impl Intercept for Marks {
    fn modify(&self, context: &mut BeforeTransmit<'_, String>) -> Result<(), String> {
        context.request_mut().headers_mut().push(("mark".to_string(), self.0.to_string()));
        let request = context.request_mut();
        request.set_uri("/marked")?;
        request.body.bytes.push(7);
        Ok(())
    }
}

fn sign(ctx: &mut Context<String>) -> Result<usize, String> {
    let request = ctx.request_mut().expect("set during serialization");
    request.headers_mut().push(("signed".to_string(), "yes".to_string()));
    request.set_uri("/signed")?;
    request.set_uri("")?;
    Ok(request.headers.len())
}

fn main() {
    let log = Arc::new(Mutex::new(vec![]));
    let body = Body { bytes: vec![1, 2], ended: Some(log.clone()) };
    let mut ctx = Context { input: Some("in".to_string()), request: Some(Request { uri: "/".to_string(), headers: vec![], body }), tries: None };
    let hooks: Vec<Arc<dyn Intercept>> = vec![Arc::new(Marks("a")), Arc::new(Marks("b"))];
    for hook in &hooks {
        let mut wrapped = BeforeTransmit::from(&mut ctx);
        hook.modify(&mut wrapped).unwrap();
    }
    println!("{:?}", sign(&mut ctx));
    if let Some(n) = ctx.tries_mut() { *n += 1; }
    ctx.tries = Some(1);
    if let Some(n) = ctx.tries_mut() { *n += 1; }
    if let Some(i) = ctx.input_mut() { i.push('!'); }
    // What is put there asks the same place first. The old body ends here.
    *ctx.request_mut().expect("set above").body_mut() = Body { bytes: vec![9, ctx.request_mut().unwrap().headers.len() as u8], ended: Some(log.clone()) };
    println!("{:?}", log.lock().unwrap());
    let mut taken = Body::default();
    std::mem::swap(&mut taken, ctx.request_mut().expect("set above").body_mut());
    println!("{:?} {:?}", taken.bytes, ctx.request.as_ref().map(|r| (r.uri.clone(), r.headers.clone(), r.body.bytes.len())));
    drop(taken);
    drop(ctx.request.take());
    let none = ctx.request_mut().is_none();
    println!("{:?} {:?} {:?} {none}", log.lock().unwrap(), ctx.input, ctx.tries);
}
