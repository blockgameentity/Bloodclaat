// A slice made by `from_raw_parts_mut` and held, lent to functions and written after, and one made beside another in a tuple.
use std::alloc::{alloc_zeroed, Layout};
use std::slice;

struct Layer {
    step: usize,
}

impl Layer {
    fn tile(&self, tiled: &mut [u8], linear: &[u8]) -> Result<usize, String> {
        if linear.len() * self.step > tiled.len() {
            return Err(format!("{} rows do not fit {}", linear.len(), tiled.len()));
        }
        for (i, b) in linear.iter().enumerate() {
            tiled[i * self.step] = *b;
        }
        Ok(linear.len())
    }
}

fn read_source(from: *const u8, out: &mut [u8]) -> Result<(), i32> {
    if from.is_null() {
        return Err(-1);
    }
    out.copy_from_slice(unsafe { slice::from_raw_parts(from, out.len()) });
    Ok(())
}

fn sum(of: &[u8]) -> u32 {
    of.iter().map(|b| u32::from(*b)).sum()
}

fn put(from: *const u8, to: *mut u8, len: usize, early: Option<&[u8]>) -> Result<u32, i32> {
    let out = unsafe { slice::from_raw_parts_mut(to, len) };
    if let Some(early) = early {
        out.copy_from_slice(early);
    } else {
        read_source(from, out)?;
        read_source(from, &mut out[2..])?;
    }
    out[0] += 1;
    Ok(sum(out) + sum(&out[1..]))
}

fn raise(out: &mut [u8]) {
    let p = out.as_mut_ptr();
    unsafe { std::ptr::copy(p, out.as_mut_ptr(), 1) };
    out[0] = 99;
}

fn show(p: *const u8) {
    println!("{:?}", unsafe { slice::from_raw_parts(p, 8) });
}

fn main() {
    let p = unsafe { alloc_zeroed(Layout::from_size_align(8, 4).unwrap()) };
    let data = [3u8, 1, 4, 1, 5, 9];
    println!("{:?}", put(data.as_ptr(), p, 4, None));
    show(p);
    println!("{:?}", put(std::ptr::null(), unsafe { p.add(1) }, 4, None));
    println!("{:?}", put(std::ptr::null(), unsafe { p.add(1) }, 3, Some(&[7, 8, 9])));
    show(p);
    let layer = Layer { step: 2 };
    for (count, room) in [(3, 7), (4, 7)] {
        let (tiled, linear) = unsafe { (slice::from_raw_parts_mut(p.add(1), room), slice::from_raw_parts(data.as_ptr(), count)) };
        let r = layer.tile(tiled, linear);
        println!("{r:?}");
        show(p);
    }
    let held = unsafe { slice::from_raw_parts_mut(p, 8) };
    println!("{}", held.len());
    held[7] = 1;
    let mut own = [5u8, 6];
    raise(&mut own);
    println!("{own:?} {}", sum(held));
}
