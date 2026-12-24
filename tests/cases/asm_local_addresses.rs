// `asm!` given the address of a local number: what it reads there is the local, and what it writes
// is seen in it.
fn load(x87: u16, mxcsr: u32) {
    unsafe {
        std::arch::asm!(
            "fldcw [{x87}]",
            "ldmxcsr [{mxcsr}]",
            x87 = in(reg) &x87,
            mxcsr = in(reg) &mxcsr,
            options(nostack, preserves_flags),
        )
    };
}

fn current() -> (u16, u32) {
    let (mut x87, mut mxcsr): (u16, u32) = (0, 0);
    unsafe {
        std::arch::asm!("fnstcw [{x87}]", x87 = in(reg) &mut x87, options(nostack, preserves_flags));
        std::arch::asm!("stmxcsr [{mxcsr}]", mxcsr = in(reg) &mut mxcsr, options(nostack, preserves_flags));
    }
    (x87, mxcsr)
}

fn main() {
    let (x87, mxcsr) = current();
    println!("{x87:#x} {mxcsr:#x}");
    load(x87 | 0x400, mxcsr | 0x2000);
    let (changed, rounded) = current();
    println!("{changed:#x} {rounded:#x}");
    load(x87, mxcsr);
    println!("{:#x}", current().1);
}
