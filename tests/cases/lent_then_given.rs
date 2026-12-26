// Lists lent to a struct that C reads, and given away once the struct is done with: returned, put into a guard with a
// `Drop`, or handed to a function. On a way out before that, the list ends there.
use std::marker::PhantomData;

#[repr(C)]
#[derive(Clone, Copy)]
struct Create<'a> { count: u32, code: *const u32, _marker: PhantomData<&'a ()> }
impl<'a> Create<'a> {
    fn new() -> Create<'a> { Create { count: 0, code: std::ptr::null(), _marker: PhantomData } }
    fn code(mut self, code: &'a [u32]) -> Self { self.count = code.len() as u32; self.code = code.as_ptr(); self }
}
#[repr(C)]
struct Output<'a> { count: u32, handles: *mut u64, _marker: PhantomData<&'a mut ()> }
impl<'a> Output<'a> {
    fn new() -> Output<'a> { Output { count: 0, handles: std::ptr::null_mut(), _marker: PhantomData } }
    fn handles(mut self, handles: &'a mut [u64]) -> Self { self.count = handles.len() as u32; self.handles = handles.as_mut_ptr(); self }
}
unsafe extern "C" fn create(info: *const Create<'_>, out: *mut Output<'_>) -> i32 {
    unsafe {
        let mut sum = 0;
        for i in 0..(*info).count as usize { sum += *(*info).code.add(i) as u64; }
        for i in 0..(*out).count as usize { *(*out).handles.add(i) = sum + i as u64; }
        if sum > 100 { -1 } else { (*out).count as i32 }
    }
}
struct Table { create: unsafe extern "C" fn(*const Create<'_>, *mut Output<'_>) -> i32 }

struct Guard { handles: Vec<u64> }
impl Drop for Guard { fn drop(&mut self) { println!("ends {:?}", self.handles); } }

struct Module { words: Vec<u32>, first: u64 }

fn module(t: &Table, words: Vec<u32>, inline: bool) -> Result<Module, String> {
    let words: Vec<u32> = words.iter().map(|w| w + 1).collect();
    if inline { return Ok(Module { words, first: 0 }); }
    let info = Create::new().code(&words);
    let mut one = vec![0u64; 1];
    let made = {
        let mut out = Output::new().handles(&mut one);
        unsafe { (t.create)(&info, &mut out) }
    };
    let first = Some(made).filter(|m| *m > 0).map(|_| one[0]).ok_or_else(|| format!("failed with {} words", words.len()))?;
    Ok(Module { words, first })
}

fn export(t: &Table, n: usize, words: &[u32]) -> Result<Vec<u64>, String> {
    let info = Create::new().code(words);
    let mut handles = vec![0u64; n];
    let result = {
        let mut out = Output::new().handles(&mut handles);
        unsafe { (t.create)(&info, &mut out) }
    };
    let mut guard = Guard { handles };
    if result < 0 { return Err(format!("export: {result}")); }
    guard.handles.push(9);
    Ok(guard.handles.clone())
}

fn main() {
    let t = Table { create };
    for (words, inline) in [(vec![1, 2, 3], false), (vec![5], true), (vec![200], false)] {
        match module(&t, words, inline) {
            Ok(m) => println!("{:?} {}", m.words, m.first),
            Err(e) => println!("{e}"),
        }
    }
    println!("{:?}", export(&t, 3, &[4, 5]));
    println!("{:?}", export(&t, 2, &[400, 5]));
}
