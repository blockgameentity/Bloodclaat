// A local struct lent to a window procedure as the number it is told, more than once.
#[repr(C)] struct Create { params: usize, cy: i32, cx: i32, name: *const u8 }
type Proc = extern "win64" fn(usize, u32, usize, isize) -> isize;
extern "win64" fn proc_(h: usize, m: u32, _: usize, l: isize) -> isize { let c = unsafe { &*(l as *const Create) }; h as isize + m as isize + c.cx as isize - c.cy as isize }
fn create(p: Proc, w: i32) -> isize { let cs = Create { params: 0, cy: 1, cx: w, name: std::ptr::null() }; let l = &cs as *const Create as isize; if p(1, 2, 0, l) == 0 || p(1, 3, 0, l) == -1 { return 0; } p(5, 6, 0, l) }
fn main() { println!("{} {}", create(proc_, 9), create(proc_, -2)); }
