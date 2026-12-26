// A guest frame: a closure run by assembly, which a call deep inside it may leave at once with a code.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

#[repr(C)]
struct Teb { id: u32, exit_frame: usize }

static NOTICES: AtomicU32 = AtomicU32::new(0);
static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn notify_all(reason: u32) { NOTICES.fetch_add(reason, Ordering::Relaxed); }

unsafe fn guest_frame<F: FnOnce() -> u32>(teb: *mut Teb, f: F) -> u32 {
    extern "C" fn call<F: FnOnce() -> u32>(f: *mut c_void) -> u32 {
        let f = unsafe { &mut *(f as *mut Option<F>) };
        f.take().expect("guest frame called twice")()
    }
    let mut f = Some(f);
    let code = unsafe {
        let frame = &raw mut (*teb).exit_frame;
        let code = victory_guest_call(call::<F>, (&raw mut f).cast(), frame);
        *frame = 0;
        code
    };
    std::mem::forget(f);
    code
}

unsafe extern "C" {
    fn victory_guest_call(f: extern "C" fn(*mut c_void) -> u32, arg: *mut c_void, frame: *mut usize) -> u32;
    fn victory_guest_exit(frame: usize, code: u32) -> !;
}

std::arch::global_asm!(
    ".globl victory_guest_call",
    ".type victory_guest_call, @function",
    "victory_guest_call:",
    ".cfi_startproc",
    "push rbp",
    ".cfi_def_cfa_offset 16",
    ".cfi_offset rbp, -16",
    "mov rbp, rsp",
    ".cfi_def_cfa_register rbp",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "sub rsp, 8",
    "mov [rdx], rsp",
    "mov rax, rdi",
    "mov rdi, rsi",
    "call rax",
    "victory_guest_resume:",
    "add rsp, 8",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "pop rbp",
    ".cfi_def_cfa rsp, 8",
    "ret",
    ".cfi_endproc",
    ".size victory_guest_call, . - victory_guest_call",
    "",
    ".globl victory_guest_exit",
    ".type victory_guest_exit, @function",
    "victory_guest_exit:",
    "mov rsp, rdi",
    "mov eax, esi",
    "lea rbp, [rsp + 48]",
    "jmp victory_guest_resume",
    ".size victory_guest_exit, . - victory_guest_exit",
);

fn run_guest(ready: impl FnOnce(), body: impl FnOnce() -> u32) -> u32 {
    let teb = Box::into_raw(Box::new(Teb { id: 7, exit_frame: 0 }));
    CURRENT.store(teb as usize, Ordering::SeqCst);
    ready();
    let code = unsafe {
        guest_frame(teb, || {
            notify_all(2);
            body()
        })
    };
    notify_all(30);
    println!("left {} {}", unsafe { (*teb).id }, unsafe { (*teb).exit_frame });
    drop(unsafe { Box::from_raw(teb) });
    code
}

fn exit_current(code: u32) -> ! {
    let teb = CURRENT.load(Ordering::SeqCst) as *mut Teb;
    unsafe { victory_guest_exit((*teb).exit_frame, code) }
}

fn deep(n: u32) -> u32 { if n == 0 { exit_current(42) } else { deep(n - 1) + 1 } }

fn main() {
    let list = vec![1u32, 2, 3];
    println!("{}", run_guest(|| println!("ready"), move || list.iter().sum()));
    println!("{}", run_guest(|| {}, || deep(3)));
    let name = String::from("guest");
    let given = Box::new(move |code: u32| println!("{name} {code}")) as Box<dyn FnOnce(u32) + Send>;
    let done = std::thread::spawn(move || {
        let code = run_guest(|| println!("in thread"), || { if deep(0) == 1 { 5 } else { 6 } });
        given(code);
    });
    done.join().unwrap();
    println!("{}", NOTICES.load(Ordering::Relaxed));
}
