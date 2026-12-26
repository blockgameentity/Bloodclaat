// A C struct with an empty array in it, which only aligns it: C cannot be given it from Blood.
//@ gap: expression: RawBorrow
#[repr(C)]
#[derive(Clone, Copy)]
struct Info { code: i32, align: [u64; 0] }
extern "C" fn fill(i: *mut Info) -> i32 { unsafe { (*i).code = 3; } 0 }
fn main() {
    let mut i = Info { code: 0, align: [] };
    println!("{} {}", fill(&mut i), i.code);
}
