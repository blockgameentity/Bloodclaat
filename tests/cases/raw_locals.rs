// `&mut` of a local struct as a pointer: in a loop that then answers with it, by `as *mut`, of a copy, and of a type parameter.
use std::mem::zeroed;
#[repr(C)]
#[derive(Clone, Copy)]
struct Stat { bsize: u64, blocks: u64, flags: i32, spare: [i32; 6] }
#[repr(C)]
struct Query { size: u64, addr: u64, start: u64, end: u64, major: u32, minor: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct SigInfo { signo: i32, errno: i32, code: i32, pad: [i32; 29] }
#[repr(C)]
#[derive(Clone, Copy)]
struct Context { ip: u64, gpr: [u64; 16] }
extern "C" fn statvfs(p: *const u8, s: *mut Stat) -> i32 {
    let mut n = 0;
    unsafe { while *p.add(n) != 0 { n += 1; } }
    if n > 3 { return -1; }
    let s = unsafe { &mut *s };
    s.bsize = 4096; s.blocks = n as u64; s.flags = 1; s.spare[2] = 9;
    0
}
extern "C" fn ask(fd: i32, q: *mut Query) -> i32 { let q = unsafe { &mut *q }; q.start = q.addr & !0xfff; q.end = q.start + q.size; q.major = fd as u32; 0 }
extern "C" fn waitid(id: i32, info: *mut SigInfo, flags: i32) -> i32 { let i = unsafe { &mut *info }; i.signo = 17; i.code = id + flags; i.pad[1] = id; if id < 0 { -1 } else { 0 } }
extern "C" fn enter(c: *const Context, to: u64) -> u64 { let c = unsafe { &*c }; c.ip + c.gpr[4] + to }

fn space(path: &str) -> Option<u64> {
    let mut at = path;
    let stats = loop {
        let mut terminated = at.as_bytes().to_vec();
        terminated.push(0);
        let mut stats: Stat = unsafe { zeroed() };
        if statvfs(terminated.as_ptr().cast(), &mut stats) == 0 { break Some(stats); }
        match at.rfind('/') { Some(n) => at = &at[..n], None => break None }
    };
    let Some(stats) = stats else { return None };
    Some(stats.bsize * stats.blocks + stats.spare[2] as u64)
}
fn range(address: u64) -> Result<Option<(u64, u64)>, i32> {
    let mut q = Query { size: size_of::<Query>() as u64, addr: address, start: 0, end: 0, major: 0, minor: 0 };
    let rc = ask(3, &mut q as *mut Query);
    if rc == 0 { return Ok(Some((q.start, q.end))); }
    Err(rc)
}
fn wait(ids: &[i32]) -> Result<i32, ()> {
    for &id in ids {
        unsafe {
            let mut info: SigInfo = zeroed();
            if waitid(id, &mut info, 5) != 0 { if id == -1 { continue; } return Err(()); }
            if info.code > 6 { return Ok(info.code + info.pad[1]); }
        }
    }
    Err(())
}
fn restore(context: &mut Context) {
    let resume = *context;
    context.ip = enter(&resume, 2);
}
fn priorities(family: u32, p: &[f32]) -> Create<'_> { Create::new().family(family).priorities(p) }
#[repr(C)]
#[derive(Clone, Copy)]
struct Create<'a> { family: u32, count: u32, at: *const f32, _of: std::marker::PhantomData<&'a ()> }
impl<'a> Create<'a> {
    fn new() -> Self { Create { family: 0, count: 0, at: std::ptr::null(), _of: std::marker::PhantomData } }
    fn family(mut self, n: u32) -> Self { self.family = n; self }
    fn priorities(mut self, p: &'a [f32]) -> Self { self.count = p.len() as u32; self.at = p.as_ptr(); self }
}
extern "C" fn create(c: *const Create<'_>) -> f32 { let c = unsafe { &*c }; (0..c.count as usize).map(|i| unsafe { *c.at.add(i) }).sum::<f32>() + c.family as f32 }
fn bytes<T: Copy>(value: T) -> Vec<u8> { unsafe { std::slice::from_raw_parts((&raw const value).cast::<u8>(), size_of::<T>()) }.to_vec() }

fn main() {
    println!("{:?} {:?}", space("a/bcd/e"), space("abcdef"));
    println!("{:?}", range(0x12345));
    println!("{:?} {:?}", wait(&[-1, 1, 2]), wait(&[-2]));
    let mut c = Context { ip: 1, gpr: [3; 16] };
    restore(&mut c);
    println!("{}", c.ip);
    let p = [1.0f32, 0.5];
    let info = priorities(2, &p);
    println!("{}", create(&info));
    println!("{:?} {:?}", bytes(7u32), bytes(1.5f64));
}
