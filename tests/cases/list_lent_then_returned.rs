// A list whose address a C struct holds while calls fill it, and which the function then answers with.
#[repr(C)]
#[derive(Clone, Copy)]
struct Fill { size: u32, count: u32, to: *mut u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Region { host: *mut u8, row: u32, high: u32 }
#[repr(C)]
struct Info { count: u32, regions: *const Region }

impl Default for Fill { fn default() -> Fill { Fill { size: 16, count: 0, to: std::ptr::null_mut() } } }
impl Region {
    fn new() -> Region { Region { host: std::ptr::null_mut(), row: 0, high: 1 } }
    fn host(mut self, p: *mut u8) -> Region { self.host = p; self }
    fn row(mut self, n: u32) -> Region { self.row = n; self }
}
impl Info {
    fn new() -> Info { Info { count: 0, regions: std::ptr::null() } }
    fn regions(mut self, r: &[Region]) -> Info { self.count = r.len() as u32; self.regions = r.as_ptr(); self }
}

extern "C" fn modes(fill: *mut Fill) -> i32 {
    let f = unsafe { &mut *fill };
    if f.to.is_null() { f.count = 5; return 0; }
    for i in 0..f.count as usize { unsafe { *f.to.add(i) = 10 + i as u32; } }
    f.count -= 1;
    0
}
extern "C" fn copy(info: *const Info) -> i32 {
    let info = unsafe { &*info };
    for i in 0..info.count as usize {
        let r = unsafe { *info.regions.add(i) };
        for k in 0..(r.row * r.high) as usize { unsafe { *r.host.add(k) = (k * 3) as u8; } }
    }
    info.count as i32 - 1
}

fn compatible(want: bool) -> Vec<u32> {
    let ask = |f: &mut Fill| -> bool { want && modes(f) == 0 };
    let mut count = Fill::default();
    if !ask(&mut count) || count.count == 0 { return Vec::new(); }
    let mut list = vec![0u32; count.count as usize];
    let mut filled = Fill::default();
    filled.count = count.count;
    filled.to = list.as_mut_ptr();
    if !ask(&mut filled) { return Vec::new(); }
    list.truncate(filled.count as usize);
    list
}

fn readback(size: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; size];
    let region = [Region::new().host(out.as_mut_ptr().cast()).row(size as u32)];
    let info = Info::new().regions(&region);
    let r = copy(&info);
    if r != 0 { return Err(format!("copy: {r}")); }
    Ok(out)
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct Entry { id: u32, offset: u32 }
#[repr(C)]
struct SpecInfo { entries: u32, at: *const Entry, size: usize, data: *const u8 }
struct Spec { entries: Vec<Entry>, data: Vec<u32>, info: SpecInfo }
impl Spec {
    fn of(ids: &[u32]) -> Option<Box<Spec>> {
        if ids.is_empty() { return None; }
        let entries = ids.iter().enumerate().map(|(i, id)| Entry { id: *id, offset: i as u32 * 4 }).collect::<Vec<_>>();
        let data = ids.iter().map(|i| i * 7).collect::<Vec<_>>();
        let mut spec = Box::new(Spec { entries, data, info: SpecInfo { entries: 0, at: std::ptr::null(), size: 0, data: std::ptr::null() } });
        spec.info.entries = spec.entries.len() as u32;
        spec.info.at = spec.entries.as_ptr();
        spec.info.size = spec.data.len() * 4;
        spec.info.data = spec.data.as_ptr().cast();
        Some(spec)
    }
}
extern "C" fn specialize(info: *const SpecInfo) -> u32 {
    let i = unsafe { &*info };
    (0..i.entries as usize).map(|k| unsafe { let e = *i.at.add(k); e.id * *i.data.add(e.offset as usize).cast::<u32>() }).sum::<u32>() + i.size as u32
}

fn main() {
    println!("{:?} {:?}", compatible(true), compatible(false));
    println!("{:?}", readback(6));
    let spec = Spec::of(&[2, 3, 4]).unwrap();
    println!("{}", specialize(&spec.info));
    println!("{}", Spec::of(&[]).is_none());
}
