// `read_volatile` and `write_volatile` of numbers, a bool and a pointer, as methods and functions.
fn main() {
    let mut bytes = [1u8, 2, 3, 4];
    let p = bytes.as_mut_ptr();
    unsafe {
        p.add(1).write_volatile(200);
        std::ptr::write_volatile(p.add(2), p.read_volatile() + 9);
        let a = p.add(1).read_volatile();
        let b = std::ptr::read_volatile(p.add(2));
        println!("{a} {b} {:?}", bytes);
    }
    let mut signed = [-5i64, 7];
    let q = signed.as_mut_ptr();
    let mut flags = [false, false];
    let f = flags.as_mut_ptr();
    let mut ptrs = [q, q];
    let pp = ptrs.as_mut_ptr();
    unsafe {
        q.write_volatile(q.read_volatile() - 100);
        f.add(1).write_volatile(true);
        pp.write_volatile(q.add(1));
        let back = pp.read_volatile();
        println!("{} {} {}", q.read_volatile(), f.add(1).read_volatile(), back.read_volatile());
    }
}
