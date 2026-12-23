use std::arch::{asm, global_asm, naked_asm};

const STEP: u32 = 7;

extern "C" fn triple(x: u64) -> u64 { x * 3 }

extern "win64" fn minus(a: u64, b: u64) -> u64 { a - b }

global_asm!(
    ".p2align 4",
    ".globl asm_case_step",
    "asm_case_step:",
    "lea eax, [rdi + {step}]",
    "ret",
    step = const STEP,
);

global_asm!(
    ".globl asm_case_tripled",
    "asm_case_tripled:",
    "sub $8, %rsp",
    "call {triple}",
    "add $8, %rsp",
    "inc %rax",
    "ret",
    triple = sym triple,
    options(att_syntax),
);

global_asm!(".globl asm_case_labels", "asm_case_labels:", ".quad 0, 0", ".globl asm_case_after", "asm_case_after:", "ret");

unsafe extern "C" {
    fn asm_case_step(x: u32) -> u32;
    fn asm_case_tripled(x: u64) -> u64;
    static asm_case_labels: u8;
    static asm_case_after: u8;
}

#[unsafe(naked)]
extern "C" fn naked_sum(a: u64, b: u64) -> u64 {
    naked_asm!("lea rax, [rdi + rsi + {one}]", "ret", one = const 1)
}

#[unsafe(naked)]
extern "win64" fn naked_first(a: u64, b: u64) -> u64 {
    naked_asm!("mov rax, rcx", "shl rax, 8", "or rax, rdx", "ret")
}

fn arithmetic(a: u64, b: u64) -> (u64, u64) {
    let mut x = a;
    let y: u64;
    unsafe {
        asm!("add {x}, {b}", x = inout(reg) x, b = in(reg) b, options(pure, nomem, nostack));
        asm!("imul {y}, {x}, 3", y = out(reg) y, x = in(reg) x, options(pure, nomem, nostack));
    }
    (x, y)
}

fn narrow(a: u32, b: u32) -> u32 {
    let sum: u32;
    unsafe {
        asm!("mov {s:e}, {a:e}", "add {s:e}, {b:e}", s = out(reg) sum, a = in(reg) a, b = in(reg) b);
    }
    sum
}

fn fixed(a: u32) -> (u32, u32) {
    let lo: u32;
    let hi: u32;
    unsafe {
        asm!("mul ecx", inlateout("eax") a => lo, lateout("edx") hi, in("ecx") 0x1000_0000u32, options(nostack));
    }
    (hi, lo)
}

fn att(a: u32) -> u32 {
    let mut x = a;
    unsafe { asm!("incl %eax", "imull $5, %eax, %eax", inout("eax") x, options(att_syntax, nostack)) };
    x
}

fn late(a: u64, b: u64) -> u64 {
    let out: u64;
    unsafe {
        asm!("mov {o}, {a}", "sub {o}, {b}", o = out(reg) out, a = in(reg) a, b = in(reg) b);
    }
    out
}

fn split(a: u64) -> u64 {
    let out: u64;
    unsafe { asm!("shl {v}, 4", v = inlateout(reg) a => out) };
    out
}

fn floats(a: f64, b: f64) -> f64 {
    let mut x = a;
    unsafe { asm!("subsd {x}, {b}", "sqrtsd {x}, {x}", x = inout(xmm_reg) x, b = in(xmm_reg) b) };
    x
}

fn pushes(a: u64) -> u64 {
    let out: u64;
    unsafe { asm!("push {a}", "push {a}", "pop {o}", "pop rax", "add {o}, rax", a = in(reg) a, o = out(reg) out, out("rax") _) };
    out
}

fn calls(a: u64) -> u64 {
    let out: u64;
    unsafe {
        asm!("call {f}", f = sym triple, inout("rdi") a => _, lateout("rax") out, clobber_abi("C"));
    }
    out
}

fn calls_win(a: u64, b: u64) -> u64 {
    let out: u64;
    unsafe {
        asm!("sub rsi, rsi", "call {f}", f = sym minus, inout("rcx") a => _, inout("rdx") b => _, lateout("rax") out, out("rsi") _, clobber_abi("win64"));
    }
    out
}

fn memory() -> (u32, u32) {
    let cw: u32;
    let csr: u32;
    unsafe {
        let p = std::alloc::alloc(std::alloc::Layout::new::<u64>()) as *mut u32;
        asm!("stmxcsr [{p}]", "fnstcw [{p} + 4]", p = in(reg) p, options(nostack));
        csr = *p & 0xffc0;
        cw = *p.add(1) & 0xffff;
        std::alloc::dealloc(p as *mut u8, std::alloc::Layout::new::<u64>());
    }
    (csr, cw)
}

pub fn run() -> String {
    let mut out = String::new();
    let (x, y) = arithmetic(40, 2);
    out.push_str(&format!("{x} {y}\n"));
    out.push_str(&format!("{} {:?}\n", narrow(u32::MAX, 3), fixed(0x123)));
    out.push_str(&format!("{} {} {}\n", att(9), late(50, 8), split(0x21)));
    out.push_str(&format!("{} {}\n", floats(20.25, 4.0), pushes(21)));
    out.push_str(&format!("{} {}\n", calls(14), calls_win(50, 8)));
    out.push_str(&format!("{:?}\n", memory()));
    unsafe {
        out.push_str(&format!("{} {}\n", asm_case_step(5), asm_case_tripled(13)));
    }
    out.push_str(&format!("{} {}\n", naked_sum(2, 3), naked_first(1, 2)));
    let from = &raw const asm_case_labels as usize;
    let to = &raw const asm_case_after as usize;
    let code = minus as *const () as usize;
    out.push_str(&format!("{} {}\n", to - from, code != 0 && code == minus as *const () as usize));
    out
}
