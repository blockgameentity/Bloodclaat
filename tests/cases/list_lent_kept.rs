// A list moved to where it is kept, after its address was taken: onto a list of the function, and into a box made raw.
extern "C" fn sum(p: *const u8, n: usize) -> u32 { (0..n).map(|i| unsafe { *p.add(i) as u32 }).sum() }
struct Tile<'a> { slot: u32, data: Option<&'a [u8]> }
struct View(u32);
enum Keep { Buf(Vec<u8>), #[allow(dead_code)] View(View) }
fn fill(at: u32, buf: &mut Vec<u8>) -> bool { buf.clear(); for i in 0..8 { buf.push((at + i) as u8); } at != 3 }
fn submit(t: &[Tile<'_>]) -> u32 { t.iter().map(|t| t.slot + t.data.map_or(100, |d| sum(d.as_ptr(), d.len()))).sum() }
fn batch(items: &[u32]) -> Option<u32> {
    let mut keep: Vec<Keep> = Vec::new();
    let mut tiles: Vec<Tile<'_>> = Vec::with_capacity(items.len());
    for &i in items {
        let mut buf = Vec::new();
        let base: *const u8 = if fill(i, &mut buf) {
            let p = buf.as_ptr();
            keep.push(Keep::Buf(buf));
            p
        } else {
            keep.push(Keep::View(View(i)));
            std::ptr::null()
        };
        for k in 0..2usize {
            if base.is_null() { tiles.push(Tile { slot: i, data: None }); continue; }
            let part = unsafe { std::slice::from_raw_parts(base.add(k * 4), 4) };
            tiles.push(Tile { slot: i, data: Some(part) });
        }
    }
    let r = submit(&tiles);
    if keep.len() > 9 { return None; }
    Some(r)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Param { kind: u32, count: u32, at: u64 }
#[repr(C)]
struct Desc { count: u32, params: *const Param }
#[repr(C)]
struct Table { desc: extern "C" fn(*mut Made) -> *const Desc, release: extern "C" fn(*mut Made) -> u32 }
#[repr(C)]
struct Made { table: &'static Table, refs: u32, desc: Desc, _params: Vec<Param>, _ranges: Vec<Vec<u32>> }
extern "C" fn made_desc(this: *mut Made) -> *const Desc { unsafe { &(*this).desc } }
extern "C" fn made_release(this: *mut Made) -> u32 {
    let left = unsafe { (*this).refs -= 1; (*this).refs };
    if left == 0 { drop(unsafe { Box::from_raw(this) }); }
    left
}
static TABLE: Table = Table { desc: made_desc, release: made_release };
fn make(kinds: &[u32]) -> *mut Made {
    let mut params = Vec::with_capacity(kinds.len());
    let mut ranges: Vec<Vec<u32>> = Vec::new();
    for &kind in kinds {
        let (count, at) = match kind {
            0 => (0, 0),
            n => {
                let mut rv = Vec::with_capacity(n as usize);
                for i in 0..n { rv.push(i * n); }
                let ptr = if rv.is_empty() { 0 } else { rv.as_ptr() as u64 };
                ranges.push(rv);
                (n, ptr)
            }
        };
        params.push(Param { kind, count, at });
    }
    let desc = Desc { count: params.len() as u32, params: if params.is_empty() { std::ptr::null() } else { params.as_ptr().cast() } };
    Box::into_raw(Box::new(Made { table: &TABLE, refs: 1, desc, _params: params, _ranges: ranges }))
}
extern "C" fn read(d: *const Desc) -> u32 {
    let d = unsafe { &*d };
    let mut n = 0;
    for i in 0..d.count as usize { let p = unsafe { *d.params.add(i) }; for k in 0..p.count as usize { n += p.kind + unsafe { *(p.at as *const u32).add(k) }; } }
    n
}
fn main() {
    println!("{:?}", batch(&[1, 3, 7]));
    let m = make(&[2, 0, 4]);
    let t = unsafe { (*m).table };
    println!("{} {}", read((t.desc)(m)), (t.release)(m));
}
