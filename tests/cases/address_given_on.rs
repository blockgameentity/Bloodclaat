// The address of a lent struct given on as a number, in an array or in a struct, through functions that keep none of it.
#[repr(C)] #[derive(Clone, Copy)] struct Record { code: u32, flags: u32, next: *mut Record, info: [usize; 3] }
#[repr(C, align(16))] #[derive(Clone, Copy)] struct Context { rip: u64, regs: [u64; 4] }
#[repr(C)] #[derive(Clone, Copy)] struct Pointers { record: *mut Record, context: *mut Context }
#[repr(C)] #[derive(Clone, Copy)] struct Dispatch { pc: u64, context: *mut Context, index: u32 }
extern "win64" fn target(a: *mut Pointers, b: u64) -> i32 { unsafe { let p = &mut *a; (*p.record).code += 1; (*p.context).rip += b; (*p.context).rip as i32 } }
extern "win64" fn language(r: *mut Record, frame: u64, c: *mut Context, d: *mut Dispatch) -> i32 { unsafe { (*r).flags += 2; (*c).regs[1] = frame; (*d).index += 1; (*d).pc = 70; 3 } }
unsafe fn frame_call(resume: &Context, f: usize, a: [u64; 4]) -> u64 {
    let f: extern "win64" fn(u64, u64, u64, u64) -> i32 = unsafe { std::mem::transmute(f) };
    f(a[0], a[1], a[2], a[3]) as u64 + resume.rip * 0
}
fn call_filter(resume: &Context, filter: usize, info: &mut Pointers) -> i32 { unsafe { frame_call(resume, filter, [info as *mut _ as u64, 4, 0, 0]) as i32 } }
fn call_handler(resume: *const Context, handler: usize, record: &mut Record, frame: u64, context: *mut Context, d: &mut Dispatch) -> i32 {
    let a = [record as *mut _ as u64, frame, context as u64, d as *mut _ as u64];
    unsafe { frame_call(&*resume, handler, a) as i32 }
}
fn record_from(c: &mut Context, r: &mut Record) {
    unsafe { std::ptr::write_bytes(r as *mut Record, 0, 1) };
    let mut violation = |kind: usize, address: usize| { r.code = 5; r.info[0] = kind; r.info[1] = address; };
    if c.rip > 0 { violation(1, 0x40) }
}
fn vectored(record: &mut Record, context: &mut Context) -> bool {
    let handlers = [target as *const () as usize; 2];
    let mut info = Pointers { record, context };
    let resume = *context;
    handlers.iter().any(|&h| call_filter(&resume, h, &mut info) == 9)
}
fn main() {
    let mut r = Record { code: 1, flags: 9, next: std::ptr::null_mut(), info: [1; 3] };
    let mut c = Context { rip: 1, regs: [0; 4] };
    record_from(&mut c, &mut r);
    println!("{} {} {:?} {}", r.code, r.flags, r.info, r.next.is_null());
    println!("{} {} {}", vectored(&mut r, &mut c), r.code, c.rip);
    let mut d = Dispatch { pc: 1, context: &mut c, index: 0 };
    let resume = c;
    let got = call_handler(&resume, language as *const () as usize, &mut r, 33, &mut c, &mut d);
    println!("{got} {} {:?} {} {}", r.flags, c.regs, d.pc, d.index);
}
