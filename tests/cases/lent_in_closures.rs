// Lists and structs lent to structs C reads, by closures whose answers outlive them: built one per item, then read together.
use std::marker::PhantomData;
#[repr(C)]
#[derive(Clone, Copy)]
struct Geometry { kind: u32, at: u64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Info<'a> { count: u32, list: *const Geometry, scratch: u64, _marker: PhantomData<&'a ()> }
impl<'a> Info<'a> {
    fn new() -> Self { Info { count: 0, list: std::ptr::null(), scratch: 0, _marker: PhantomData } }
    fn geometries(mut self, list: &'a [Geometry]) -> Self { self.count = list.len() as u32; self.list = list.as_ptr(); self }
    fn scratch(mut self, at: u64) -> Self { self.scratch = at; self }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Code<'a> { size: usize, words: *const u32, _marker: PhantomData<&'a ()> }
impl<'a> Code<'a> {
    fn new() -> Self { Code { size: 0, words: std::ptr::null(), _marker: PhantomData } }
    fn code(mut self, words: &'a [u32]) -> Self { self.size = words.len(); self.words = words.as_ptr(); self }
}
unsafe extern "C" fn total(n: u32, infos: *const Info<'_>) -> u64 {
    let mut sum = 0;
    for i in 0..n as usize {
        let info = unsafe { *infos.add(i) };
        for k in 0..info.count as usize { let g = unsafe { *info.list.add(k) }; sum = sum * 3 + g.kind as u64 + g.at + info.scratch; }
    }
    sum
}
unsafe extern "C" fn words(code: *const Code<'_>) -> u64 { let c = unsafe { *code }; (0..c.size).map(|i| unsafe { *c.words.add(i) } as u64).sum() }
struct Table { total: unsafe extern "C" fn(u32, *const Info<'_>) -> u64, words: unsafe extern "C" fn(*const Code<'_>) -> u64 }

struct Build { kinds: Vec<u32>, scratch: u64 }
fn geometries(kinds: &[u32]) -> Vec<Geometry> { kinds.iter().map(|k| Geometry { kind: *k, at: *k as u64 * 100 }).collect() }
fn record(t: &Table, builds: &[Build]) -> u64 {
    let geoms: Vec<_> = builds.iter().map(|b| geometries(&b.kinds)).collect();
    let infos: Vec<_> = builds.iter().zip(&geoms).map(|(b, g)| Info::new().geometries(g).scratch(b.scratch)).collect();
    let room: Vec<Vec<u64>> = builds.iter().map(|b| vec![b.scratch; 4]).collect();
    unsafe { (t.total)(infos.len() as u32, infos.as_ptr()) + room[0][0] }
}
struct Module { words: Vec<u32>, inline: bool }
impl Module { fn inline_code(&self) -> Option<&[u32]> { if self.inline { Some(&self.words) } else { None } } }
struct Stage<'a> { module: &'a Module, at: u32 }
fn graphics(t: &Table, stages: &[Stage<'_>]) -> Result<Vec<u64>, String> {
    if stages.is_empty() { return Err("no stage".to_owned()); }
    let modules: Vec<Option<Code<'_>>> = stages.iter().map(|s| s.module.inline_code().map(|code| Code::new().code(code))).collect();
    let noise: Vec<Vec<u32>> = (0..4).map(|n| vec![n; 3]).collect();
    Ok(modules.iter().zip(stages).map(|(m, s)| match m { Some(code) => s.at as u64 + unsafe { (t.words)(code) }, None => noise[1][1] as u64 }).collect())
}
fn main() {
    let t = Table { total, words };
    println!("{}", record(&t, &[Build { kinds: vec![1, 2, 3], scratch: 5 }, Build { kinds: vec![4], scratch: 6 }, Build { kinds: vec![], scratch: 7 }]));
    let (a, b) = (Module { words: vec![1, 2, 3], inline: true }, Module { words: vec![9], inline: false });
    println!("{:?} {:?}", graphics(&t, &[Stage { module: &a, at: 10 }, Stage { module: &b, at: 20 }, Stage { module: &a, at: 30 }]), graphics(&t, &[]));
}
