// Structs of `libc` that a call fills by address: `siginfo_t`, `statvfs`, `sigaction`, and one given to `ioctl`.
//@ gaps-in: libc
use std::mem::zeroed;

fn may_reap(pid: u32) -> bool {
    unsafe {
        let mut info: libc::siginfo_t = zeroed();
        let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
        if libc::waitid(libc::P_PID, pid, &mut info, flags) != 0 { return true; }
        info.si_pid() != 0 && matches!(info.si_code, libc::CLD_EXITED | libc::CLD_KILLED | libc::CLD_DUMPED)
    }
}
fn blocks(path: &str) -> Option<bool> {
    let mut at = std::path::Path::new(path);
    let stats = loop {
        let mut terminated = at.to_string_lossy().as_bytes().to_vec();
        terminated.push(0);
        let mut stats: libc::statvfs = unsafe { zeroed() };
        if unsafe { libc::statvfs(terminated.as_ptr().cast(), &mut stats) } == 0 { break Some(stats); }
        match at.parent() { Some(p) => at = p, None => break None }
    };
    let Some(stats) = stats else { return None };
    Some(stats.f_blocks >= stats.f_bavail && stats.f_bsize > 0)
}
#[repr(C)]
struct Size { rows: u16, cols: u16, x: u16, y: u16 }
fn window(fd: i32) -> Result<(u16, u16), i32> {
    unsafe extern "C" { fn ioctl(fd: i32, request: u64, ...) -> i32; }
    let mut q = Size { rows: 0, cols: 0, x: 0, y: 0 };
    let rc = unsafe { ioctl(fd, 0x5413, &mut q as *mut Size) };
    if rc == 0 { return Ok((q.rows, q.cols)); }
    Err(rc)
}
fn trap_data(si: &libc::siginfo_t) -> u64 {
    unsafe { (si as *const libc::siginfo_t).cast::<u8>().add(24).cast::<u64>().read_unaligned() }
}
fn handler_now() -> bool {
    unsafe {
        let mut old: libc::sigaction = zeroed();
        libc::sigaction(libc::SIGUSR1, std::ptr::null(), &mut old) == 0 && old.sa_sigaction == libc::SIG_DFL
    }
}
fn main() {
    println!("{}", may_reap(0x3fff_fff0));
    println!("{:?} {:?}", blocks("/no/such/place"), blocks("no-such-place-at-all"));
    println!("{:?}", window(-1));
    let si: libc::siginfo_t = unsafe { zeroed() };
    println!("{}", trap_data(&si));
    println!("{}", handler_now());
}
