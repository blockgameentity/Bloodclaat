// Addresses of lists that other lists or a parameter hold, put in C structs.
#[repr(C)]
#[derive(Clone, Copy)]
struct Scan { size: u64, vec: u64, len: u64 }
extern "C" fn ioctl(fd: i32, a: *mut Scan) -> i32 {
    let a = unsafe { &mut *a };
    let p = a.vec as *mut u64;
    for i in 0..a.len.min(3) as usize { unsafe { *p.add(i) = a.size + i as u64 + fd as u64; } }
    a.len.min(3) as i32
}
struct Dirty { fd: i32, buf: Vec<u64> }
impl Dirty {
    fn scan(&mut self, at: u64, mut each: impl FnMut(u64)) -> Result<(), String> {
        let mut at = at;
        while at < 3 {
            let mut a = Scan { size: at * 100, vec: self.buf.as_mut_ptr() as u64, len: self.buf.len() as u64 };
            let n = ioctl(self.fd, &mut a);
            if n < 0 { return Err(format!("scan {at}")); }
            for r in &self.buf[..n as usize] { each(*r); }
            at += 1;
        }
        Ok(())
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Region { host: *const u8, row: u32 }
#[repr(C)]
struct Info { count: u32, regions: *const Region }
extern "C" fn copy(info: *const Info) -> u32 {
    let info = unsafe { &*info };
    (0..info.count as usize).map(|i| unsafe { let r = *info.regions.add(i); (0..r.row as usize).map(|k| *r.host.add(k) as u32).sum::<u32>() }).sum()
}
fn upload(bytes: &[u8]) -> Result<u32, String> {
    let region = [Region { host: bytes.as_ptr().cast(), row: bytes.len() as u32 }];
    let info = Info { count: 1, regions: region.as_ptr() };
    let r = copy(&info);
    if r == 0 { Err("copy".into()) } else { Ok(r) }
}
fn levels(of: &[(u32, &[u8])]) -> Result<u32, String> {
    let mut regions = Vec::with_capacity(of.len());
    for &(mip, rows) in of {
        if rows.is_empty() { return Err(format!("mip {mip}")); }
        regions.push(Region { host: rows.as_ptr().cast(), row: rows.len() as u32 });
    }
    let info = Info { count: regions.len() as u32, regions: regions.as_ptr() };
    Ok(copy(&info))
}
#[repr(C)]
struct Props { id: u32, name: [std::ffi::c_char; 16] }
fn name(p: &Props) -> String {
    let end = p.name.iter().position(|&c| c == 0).unwrap_or(p.name.len());
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(p.name.as_ptr().cast::<u8>(), end) }).into_owned()
}
fn main() {
    let mut d = Dirty { fd: 7, buf: vec![0; 8] };
    let mut sum = 0;
    println!("{:?}", d.scan(0, |x| sum += x));
    println!("{sum}");
    println!("{:?} {:?}", upload(&[1, 2, 3]), upload(&[]));
    println!("{:?} {:?}", levels(&[(0, &[1, 2]), (1, &[5])]), levels(&[(0, &[])]));
    let mut p = Props { id: 3, name: [0; 16] };
    p.name[0] = b'h' as _; p.name[1] = b'i' as _;
    println!("{} {}", name(&p), p.id);
}
