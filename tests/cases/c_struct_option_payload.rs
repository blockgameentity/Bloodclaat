//! The address of a struct in a local `Option`, put into another C struct in the branch, and `map` with a builder that keeps an address.
use std::ffi::c_void;
use std::marker::PhantomData;
#[repr(C)]
#[derive(Clone, Copy)]
struct ModuleInfo<'a> { kind: u32, p_next: *const c_void, size: usize, code: *const u32, _m: PhantomData<&'a ()> }
impl<'a> ModuleInfo<'a> {
    fn new() -> Self { ModuleInfo { kind: 100, p_next: std::ptr::null(), size: 0, code: std::ptr::null(), _m: PhantomData } }
    fn code(mut self, code: &'a [u32]) -> Self { self.size = code.len(); self.code = code.as_ptr(); self }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Stage<'a> { kind: u32, p_next: *const c_void, flags: u32, _m: PhantomData<&'a ()> }
struct Shader { words: Vec<u32>, inline: bool }
impl Shader { fn inline_code(&self) -> Option<&[u32]> { if self.inline { Some(&self.words) } else { None } } }
type Sum = unsafe extern "C" fn(*const Stage, u32) -> u32;
unsafe extern "C" fn sum(stage: *const Stage, n: u32) -> u32 {
    let mut total = 0;
    for i in 0..n as usize {
        let s = unsafe { &*stage.add(i) };
        total += s.flags;
        let m = s.p_next.cast::<ModuleInfo>();
        if !m.is_null() { let m = unsafe { &*m }; total += m.kind + m.size as u32 + unsafe { *m.code }; }
    }
    total
}
fn create(call: Sum, shader: &Shader) -> u32 {
    let mut inline = shader.inline_code().map(|code| ModuleInfo::new().code(code));
    let mut stage = Stage { kind: 1, p_next: std::ptr::null(), flags: 7, _m: PhantomData };
    if let Some(ref mut m) = inline { stage.p_next = std::ptr::from_mut(m).cast::<c_void>(); }
    unsafe { call(&stage, 1) }
}
fn main() {
    println!("{} {}", create(sum, &Shader { words: vec![1000, 1], inline: true }), create(sum, &Shader { words: vec![1], inline: false }));
}
