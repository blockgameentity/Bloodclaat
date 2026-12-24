// A struct aligned to more than its fields ask for, whose address is given to instructions that
// need the alignment, and read and written through references and as a whole.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Context {
    lanes: [u64; 4],
    flags: u32,
    rip: u64,
}

impl Context {
    fn zeroed() -> Self {
        Context { lanes: [0; 4], flags: 0, rip: 0 }
    }
    fn sum(&self) -> u64 {
        self.lanes[0] + self.lanes[1] + self.lanes[2] + self.lanes[3]
    }
}

unsafe extern "C" fn double(at: *mut Context) {
    unsafe {
        std::arch::asm!(
            "movaps xmm0, [{at}]",
            "paddq xmm0, xmm0",
            "movaps [{at}], xmm0",
            at = in(reg) at,
            out("xmm0") _,
        );
    }
}

fn run(context: &mut Context) {
    let call: unsafe extern "C" fn(*mut Context) = double;
    context.flags += 1;
    context.lanes[3] = 7;
    unsafe { call(context) };
}

fn main() {
    let odd: u8 = 1;
    let mut context = Context::zeroed();
    context.lanes[0] = odd as u64;
    context.lanes[1] = 2;
    context.rip = 9;
    run(&mut context);
    let mut saved = context;
    run(&mut saved);
    println!("{} {} {}", context.sum(), context.flags, context.rip);
    println!("{} {} {}", saved.sum(), saved.flags, saved.rip);
    context = saved;
    println!("{}", context.sum());
}
