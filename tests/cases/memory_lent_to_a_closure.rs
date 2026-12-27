//! A slice made from an address that is given to a closure: a parameter, one held in a local, a `dyn Fn`, and one by name.

fn with<T>(base: *mut u8, len: usize, f: impl FnOnce(&mut [u8]) -> T) -> Option<T> {
    if len > 64 {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts_mut(base, len) };
    Some(f(bytes))
}

fn load(
    base: *mut u8,
    mut blob_into: impl FnMut(&str, &mut [u8]) -> Result<(), String>,
) -> Result<(), String> {
    for (i, name) in ["a", "bcd"].iter().enumerate() {
        let dst = unsafe { std::slice::from_raw_parts_mut(base.add(i * 4), 4) };
        blob_into(name, dst)?;
    }
    Ok(())
}

fn fill(out: &mut [u8], with: u8) -> usize {
    for (i, b) in out.iter_mut().enumerate() {
        *b = with.wrapping_add(i as u8);
    }
    out.len()
}

fn staged(base: *mut u8, n: usize, twice: bool) -> Result<usize, i32> {
    let decode = |out: &mut [u8]| -> Result<usize, i32> {
        if out.is_empty() {
            return Err(-1);
        }
        Ok(fill(out, if twice { 9 } else { 1 }))
    };
    let out = unsafe { std::slice::from_raw_parts_mut(base, n) };
    let written = decode(out)?;
    Ok(written)
}

fn by_dyn(base: *mut u16, f: &dyn Fn(&mut [u16], u16)) {
    f(unsafe { std::slice::from_raw_parts_mut(base, 3) }, 300);
}

fn last(out: &mut [u8]) -> u8 {
    out.reverse();
    out[out.len() - 1]
}

// A function that is lent the memory and gives it on.
fn on(out: &mut [u8], f: impl Fn(&mut [u8])) {
    f(&mut out[1..3]);
    f(out);
}

fn through(base: *mut u8) {
    on(unsafe { std::slice::from_raw_parts_mut(base, 5) }, |b| {
        b[0] += 1
    });
}

fn main() {
    let mut memory = [0u16; 16];
    let base = memory.as_mut_ptr().cast::<u8>();
    let show = |n: usize| {
        let there = unsafe { std::slice::from_raw_parts(base as *const u8, n) };
        println!("{there:?}");
    };
    let mut seen = 0;
    println!(
        "{:?} {:?}",
        with(base, 5, |b| fill(b, 3)),
        with(base, 65, |b| b.len())
    );
    println!(
        "{:?}",
        with(base, 3, |b| {
            seen += b[2];
            b[2] = 0
        })
    );
    println!("{seen}");
    show(6);
    let loaded = load(base, |name, out| {
        if name.len() > 2 {
            out[1] = 200;
            return Err(name.to_owned());
        }
        fill(out, 40);
        Ok(())
    });
    println!("{loaded:?}");
    show(8);
    println!(
        "{:?} {:?} {:?}",
        staged(base, 3, true),
        staged(base, 2, false),
        staged(base, 0, false)
    );
    show(4);
    println!("{:?}", with(base, 4, last));
    show(4);
    through(base);
    show(6);
    by_dyn(unsafe { base.add(8) }.cast(), &|b, by| {
        b.iter_mut().for_each(|x| *x += by)
    });
    show(16);
}
