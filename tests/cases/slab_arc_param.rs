//! A list in an object at a C address, read through a reference parameter: walked by a closure, and lent whole.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[repr(C)]
struct Object {
    table: *const *const (),
    refs: AtomicU32,
}
struct Shader {
    stage: &'static str,
    hash: String,
}
#[repr(C)]
struct Pipeline {
    object: Object,
    shaders: Arc<[Arc<Shader>]>,
}

fn pipeline<'a>(this: *const Object) -> &'a Pipeline {
    unsafe { &*this.cast::<Pipeline>() }
}
fn skipped_among(shaders: &[Arc<Shader>]) -> Option<String> {
    shaders.iter().find(|s| s.hash.len() > 3).map(|s| s.hash.clone())
}
fn skipped(p: &Pipeline) -> Option<String> {
    skipped_among(&p.shaders)
}
fn build(p: &Pipeline) -> Option<usize> {
    if p.shaders.iter().any(|s| s.stage == "mesh" || s.stage == "pixel") {
        return None;
    }
    let shader = Arc::clone(p.shaders.iter().find(|s| s.stage == "compute")?);
    Some(shader.hash.len())
}
fn bound(this: *const Object) -> bool {
    let p = pipeline(this);
    p.shaders.iter().any(|s| s.stage == "mesh")
}
fn made(stages: &[&'static str]) -> *const c_void {
    let shaders = stages.iter().map(|s| Arc::new(Shader { stage: *s, hash: format!("{s}")[1..].to_string() })).collect();
    Box::into_raw(Box::new(Pipeline { object: Object { table: std::ptr::null(), refs: AtomicU32::new(1) }, shaders })).cast()
}
fn main() {
    for stages in [&["mesh", "pixel"][..], &["compute"], &[]] {
        let this: *const Object = made(stages).cast();
        let p = pipeline(this);
        println!("{} {:?} {:?} {}", bound(this), build(p), skipped(p), p.object.refs.fetch_sub(1, Ordering::AcqRel));
        println!("{}", p.object.table.is_null());
        drop(unsafe { Box::from_raw(this.cast_mut().cast::<Pipeline>()) });
    }
}
