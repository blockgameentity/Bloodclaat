// References to structs compared by where they are, not by what they hold.
use std::ffi::c_void;
use std::sync::LazyLock;

#[derive(Debug)]
pub struct Module { pub name: &'static str, pub dlls: &'static [&'static str], pub exports: Vec<u32> }

static MODULES: LazyLock<Vec<Module>> = LazyLock::new(all);

fn module(name: &'static str) -> Module { Module { name, dlls: &["k"], exports: vec![1, 2] } }
fn all() -> Vec<Module> { vec![module("a"), module("b"), Module { name: "a", dlls: &["other"], exports: vec![] }] }
fn registry() -> &'static [Module] { &MODULES }
fn handle(m: &Module) -> *mut c_void { m as *const Module as *mut c_void }

fn providers(handle_of: *mut c_void, dll: &str) -> Vec<usize> {
    let Some(m) = registry().iter().find(|m| handle(m) == handle_of) else { return vec![99] };
    let found = registry().iter().filter(|other| std::ptr::eq(*other, m) || other.dlls.iter().any(|d| *d == dll));
    found.map(|m| m.exports.len()).collect()
}

struct Device { id: u32, log: std::sync::Mutex<Vec<u32>> }
impl Drop for Device { fn drop(&mut self) { println!("drop {} {:?}", self.id, self.log.lock().unwrap()); } }
struct Buffer<'a> { device: &'a Device, open: bool }
impl<'a> Buffer<'a> { fn device(&self) -> &'a Device { self.device } }
struct Decoder<'a> { device: &'a Device }
impl Decoder<'_> {
    fn record(&self, b: &Buffer<'_>) -> bool {
        if b.open || !std::ptr::eq(b.device(), self.device) { return false; }
        self.device.log.lock().unwrap().push(self.device.id);
        true
    }
}

struct Fixed { n: u32 }
static ONE: Fixed = Fixed { n: 7 };
static TWO: Fixed = Fixed { n: 7 };
static BOTH: [Fixed; 2] = [Fixed { n: 7 }, Fixed { n: 7 }];
fn which(f: &Fixed) -> String {
    format!("{} {} {} {} {}", f.n, std::ptr::eq(f, &ONE), std::ptr::eq(f, &TWO), std::ptr::eq(f, &BOTH[0]), std::ptr::eq(f, &BOTH[1]))
}

fn main() {
    let r = registry();
    println!("{:?} {:?} {:?}", providers(handle(&r[0]), "none"), providers(handle(&r[1]), "other"), providers(std::ptr::null_mut(), "k"));
    println!("{:?} {}", r[2], handle(&r[0]) == handle(&registry()[0]));
    let (a, b) = (Device { id: 1, log: Default::default() }, Device { id: 1, log: Default::default() });
    let d = Decoder { device: &a };
    println!("{} {} {}", d.record(&Buffer { device: &a, open: false }), d.record(&Buffer { device: &b, open: false }), d.record(&Buffer { device: &a, open: true }));
    println!("{} | {} | {} | {}", which(&ONE), which(&TWO), which(&BOTH[0]), which(&BOTH[1]));
    let own = Fixed { n: 7 };
    println!("{} {}", which(&own), std::ptr::eq(&own, &own));
    let moved = Box::new(own);
    println!("{} {}", which(&moved), std::ptr::eq(&*moved, &*moved));
}
