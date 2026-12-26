// Strings of narrow and wide units, read and written through a `*mut T` by functions that C calls per width.
trait Unit: Copy + Eq + Default + Into<u32> + 'static { fn from_u32(value: u32) -> Self; }
impl Unit for u8 { fn from_u32(value: u32) -> Self { value as u8 } }
impl Unit for u16 { fn from_u32(value: u32) -> Self { value as u16 } }

unsafe fn len<T: Unit>(s: *const T) -> usize {
    let mut n = 0;
    while unsafe { s.add(n).read_unaligned() } != T::default() { n += 1; }
    n
}
unsafe fn units<'a, T: Unit>(s: *const T) -> &'a [T] { unsafe { std::slice::from_raw_parts(s, len(s)) } }
unsafe fn units_max<'a, T: Unit>(s: *const T, max: usize) -> &'a [T] {
    let mut n = 0;
    while n < max && unsafe { s.add(n).read_unaligned() } != T::default() { n += 1; }
    unsafe { std::slice::from_raw_parts(s, n) }
}
fn ascii_lower<T: Unit>(c: T) -> u32 { let c: u32 = c.into(); if (65..91).contains(&c) { c + 32 } else { c } }
unsafe fn compare_folded<T: Unit>(a: *const T, b: *const T, count: usize) -> i32 {
    for i in 0..count {
        let (x, y) = unsafe { (ascii_lower(a.add(i).read_unaligned()), ascii_lower(b.add(i).read_unaligned())) };
        if x != y || x == 0 { return x as i32 - y as i32; }
    }
    0
}
unsafe fn copy_s<T: Unit>(dst: *mut T, size: usize, src: *const T) -> i32 {
    if dst.is_null() || size == 0 { return 22; }
    if src.is_null() { unsafe { *dst = T::default() }; return 22; }
    for i in 0..size {
        unsafe {
            let c = src.add(i).read_unaligned();
            dst.add(i).write_unaligned(c);
            if c == T::default() { return 0; }
        }
    }
    unsafe { *dst = T::default() };
    34
}
unsafe fn upper<T: Unit>(s: *mut T) {
    for i in 0..unsafe { len(s) } {
        let c: u32 = unsafe { s.add(i).read_unaligned() }.into();
        if (97..123).contains(&c) { unsafe { s.add(i).write_unaligned(T::from_u32(c - 32)) }; }
    }
}
unsafe fn tok<T: Unit>(string: *mut T, delimiters: *const T, context: *mut *mut T) -> *mut T {
    if context.is_null() || delimiters.is_null() || (string.is_null() && unsafe { *context }.is_null()) { return std::ptr::null_mut(); }
    let delimiters = unsafe { units(delimiters) };
    let mut p = if string.is_null() { unsafe { *context } } else { string };
    unsafe {
        while *p != T::default() && delimiters.contains(&*p) { p = p.add(1); }
        let token = p;
        while *p != T::default() && !delimiters.contains(&*p) { p = p.add(1); }
        let found = p != token;
        if *p != T::default() { *p = T::default(); p = p.add(1); }
        *context = p;
        if found { token } else { std::ptr::null_mut() }
    }
}

extern "C" fn narrow_tok(s: *mut i8, by: *const i8, context: *mut *mut i8) -> *mut i8 { unsafe { tok(s.cast::<u8>(), by.cast::<u8>(), context.cast()) }.cast() }
extern "C" fn wide_tok(s: *mut u16, by: *const u16, context: *mut *mut u16) -> *mut u16 { unsafe { tok(s, by, context) } }

unsafe extern "C" { fn calloc(n: usize, size: usize) -> *mut std::ffi::c_void; }
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

fn main() {
    let mut text = *b"one, two;;three\0";
    let context: *mut *mut i8 = unsafe { calloc(1, 8) }.cast();
    let mut at = narrow_tok(text.as_mut_ptr().cast(), c", ;".as_ptr().cast(), context);
    while !at.is_null() {
        println!("{}", String::from_utf8_lossy(unsafe { units(at.cast::<u8>()) }));
        at = narrow_tok(std::ptr::null_mut(), c", ;".as_ptr().cast(), context);
    }
    let mut text = wide("één twee");
    let by = wide(" ");
    let context: *mut *mut u16 = unsafe { calloc(1, 8) }.cast();
    let mut at = wide_tok(text.as_mut_ptr(), by.as_ptr(), context);
    while !at.is_null() {
        println!("{:?}", unsafe { units_max(at, 3) });
        at = wide_tok(std::ptr::null_mut(), by.as_ptr(), context);
    }
    let mut room = [7u16; 6];
    let from = wide("abc");
    println!("{} {room:?}", unsafe { copy_s(room.as_mut_ptr(), 6, from.as_ptr()) });
    unsafe { upper(room.as_mut_ptr()) };
    println!("{room:?} {}", unsafe { compare_folded(room.as_ptr(), from.as_ptr(), usize::MAX) });
    println!("{} {room:?}", unsafe { copy_s(room.as_mut_ptr(), 2, from.as_ptr()) });
    let mut small = [1u8; 4];
    println!("{} {small:?}", unsafe { copy_s(small.as_mut_ptr(), 4, b"xyz\0".as_ptr()) });
    println!("{} {}", unsafe { len(small.as_ptr()) }, unsafe { compare_folded(small.as_ptr(), b"XYa\0".as_ptr(), 9) });
}
