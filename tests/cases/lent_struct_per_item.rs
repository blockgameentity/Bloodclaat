// A struct lent to a struct C reads, per turn of a loop and by a closure run per item, whose answers are read together.
use std::marker::PhantomData;
#[repr(C)]
#[derive(Clone, Copy)]
struct Spec { count: u32, size: u64, at: u64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Info<'a> { stage: u32, spec: *const Spec, _marker: PhantomData<&'a ()> }
impl<'a> Info<'a> {
    fn new(stage: u32) -> Self { Info { stage, spec: std::ptr::null(), _marker: PhantomData } }
    fn spec(mut self, spec: &'a Spec) -> Self { self.spec = spec; self }
}
unsafe extern "C" fn total(n: u32, infos: *const Info<'_>) -> u64 {
    let mut sum = 0;
    for i in 0..n as usize {
        let info = unsafe { *infos.add(i) };
        sum = sum * 7 + info.stage as u64;
        if !info.spec.is_null() { let s = unsafe { *info.spec }; sum += s.count as u64 * 1000 + s.size * 10 + s.at; }
    }
    sum
}
struct Table { total: unsafe extern "C" fn(u32, *const Info<'_>) -> u64 }
struct Module { spec: Option<Spec> }
impl Module { fn spec(&self) -> Option<&Spec> { self.spec.as_ref() } }

fn looped(t: &Table, modules: &[Module]) -> u64 {
    let mut infos = Vec::new();
    for (at, m) in modules.iter().enumerate() {
        let info = Info::new(at as u32);
        infos.push(match m.spec() { Some(spec) => info.spec(spec), None => info });
    }
    let noise: Vec<Vec<u64>> = (0..40).map(|n| vec![n; 3]).collect();
    unsafe { (t.total)(infos.len() as u32, infos.as_ptr()) + noise[3][0] }
}
fn mapped(t: &Table, modules: &[Module]) -> u64 {
    let infos: Vec<Info<'_>> = modules.iter().map(|m| m.spec().map(|s| Info::new(3).spec(s)).unwrap_or(Info::new(4))).collect();
    let noise: Vec<Vec<u64>> = (0..40).map(|n| vec![n; 3]).collect();
    unsafe { (t.total)(infos.len() as u32, infos.as_ptr()) + noise[2][0] }
}
fn main() {
    let t = Table { total };
    let modules: Vec<Module> = (0..9).map(|n| Module { spec: if n % 3 == 1 { None } else { Some(Spec { count: n, size: 8, at: n as u64 * 2 }) } }).collect();
    println!("{} {}", looped(&t, &modules), mapped(&t, &modules));
    println!("{} {}", looped(&t, &modules[..1]), mapped(&t, &[]));
}
