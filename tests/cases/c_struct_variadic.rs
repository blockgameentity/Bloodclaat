//! `&mut` of a C struct given to a variadic C function, as `ioctl` is.
#[repr(C)]
struct Winsize { rows: u16, cols: u16, x: u16, y: u16 }
#[repr(C)]
struct Pipe { a: i32, b: i32 }
fn main() {
    unsafe extern "C" {
        fn ioctl(fd: i32, request: u64, ...) -> i32;
        fn pipe(fds: *mut i32) -> i32;
        fn write(fd: i32, at: *const u8, n: usize) -> isize;
        fn syscall(n: i64, ...) -> i64;
    }
    let mut fds = [0i32; 2];
    unsafe { pipe(fds.as_mut_ptr()) };
    unsafe { write(fds[1], b"hello".as_ptr(), 5) };
    let mut n = Pipe { a: -1, b: 9 };
    // FIONREAD writes an int.
    let rc = unsafe { ioctl(fds[0], 0x541B, &mut n as *mut Pipe) };
    println!("{rc} {} {}", n.a, n.b);
    let mut w = Winsize { rows: 1, cols: 2, x: 3, y: 4 };
    let rc = unsafe { ioctl(fds[0], 0x5413, &mut w as *mut Winsize) };
    println!("{rc} {} {} {} {}", w.rows, w.cols, w.x, w.y);
    let zero = Pipe { a: 0, b: 0 };
    let rc = unsafe { syscall(1, fds[1], &zero as *const Pipe, 8usize) };
    println!("{rc}");
}
