//! A shared list of shared values with a `OnceLock`, in an object at a C address, read through a reference parameter.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

#[repr(C)]
struct Object {
    table: *const *const (),
    refs: AtomicU32,
}
struct Shader {
    stage: &'static str,
    hash: OnceLock<String>,
}
impl Shader {
    fn hash(&self) -> &str {
        self.hash.get_or_init(|| format!("{}!", self.stage)).as_str()
    }
}
#[repr(C)]
struct Pipeline {
    object: Object,
    shaders: Arc<[Arc<Shader>]>,
    bound: AtomicBool,
}

fn pipeline<'a>(this: *const Object) -> &'a Pipeline {
    unsafe { &*this.cast::<Pipeline>() }
}
fn skipped_among(shaders: &[Arc<Shader>]) -> Option<String> {
    if let Some(s) = shaders.iter().find(|s| s.stage == "compute" && s.hash().len() > 3) {
        return Some(s.hash().to_string());
    }
    None
}
fn skipped(p: &Pipeline) -> Option<String> {
    skipped_among(&p.shaders)
}
fn build(p: &Pipeline) -> Option<usize> {
    if p.shaders.iter().any(|s| s.stage == "mesh" || s.stage == "pixel") {
        return None;
    }
    let shader = Arc::clone(p.shaders.iter().find(|s| s.stage == "compute")?);
    Some(shader.hash().len())
}
fn bound(this: *const Object) -> usize {
    let p = pipeline(this);
    if p.bound.load(Ordering::Relaxed) || p.bound.swap(true, Ordering::Relaxed) {
        return 0;
    }
    if p.shaders.iter().any(|s| s.stage == "mesh") {
        return 1000;
    }
    let mut n = 1;
    for shader in p.shaders.iter() {
        n += shader.hash().len();
    }
    n
}
fn made(stages: &[&'static str]) -> *const Object {
    let shaders: Vec<Arc<Shader>> = stages.iter().map(|s| Arc::new(Shader { stage: *s, hash: OnceLock::new() })).collect();
    let shaders = if stages.len() == 1 { Arc::from(shaders) } else { shaders.into() };
    let object = Object { table: std::ptr::null(), refs: AtomicU32::new(1) };
    Box::into_raw(Box::new(Pipeline { object, shaders, bound: AtomicBool::new(false) })).cast()
}
fn shared(n: usize) -> (Arc<[Arc<Shader>]>, Arc<Shader>) {
    let all: Vec<Arc<Shader>> = (0..n).map(|_| Arc::new(Shader { stage: "hull", hash: OnceLock::new() })).collect();
    let one: Arc<Shader> = Shader { stage: "domain", hash: OnceLock::new() }.into();
    (all.into(), one)
}
fn main() {
    let (all, one) = shared(2);
    let again = all.clone();
    println!("{} {} {}", all.len(), again.len(), one.hash());
    for stages in [&["mesh", "pixel"][..], &["vertex", "compute"], &[]] {
        let this = made(stages);
        let p = pipeline(this);
        println!("{} {} {:?} {:?}", bound(this), bound(this), build(p), skipped(p));
        println!("{} {}", p.object.table.is_null(), p.object.refs.fetch_sub(1, Ordering::AcqRel));
        drop(unsafe { Box::from_raw(this.cast_mut().cast::<Pipeline>()) });
    }
}
