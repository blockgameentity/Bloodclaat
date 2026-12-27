use std::alloc::{alloc_zeroed, Layout as Shape};
use std::slice;

use jobs::{copy_fast, Layout};

struct Buffer {
    base: *mut u8,
    size: usize,
}

impl Buffer {
    unsafe fn bytes_mut(&self, at: usize, len: usize) -> Option<&mut [u8]> {
        (at + len <= self.size).then(|| unsafe { slice::from_raw_parts_mut(self.base.add(at), len) })
    }
}

fn copy_rows(rows: usize, src: &[u8], dst: &mut [u8]) -> Option<()> {
    for r in 0..rows {
        copy_fast(&mut dst[r * 2..r * 2 + 1], src.get(r..r + 1)?);
    }
    Some(())
}

fn upload(b: &Buffer, at: usize, src: &[u8]) -> Result<(), String> {
    let dst = unsafe { b.bytes_mut(at, src.len()) }.ok_or_else(|| "outside".to_owned())?;
    copy_rows(src.len() / 2, src, dst).ok_or_else(|| "short".to_owned())
}

fn tile_into(layout: &Layout, tiled: *mut u8, room: usize, linear: *const u8, len: usize) -> i32 {
    let (tiled, linear) = unsafe { (slice::from_raw_parts_mut(tiled.add(1), room - 1), slice::from_raw_parts(linear, len)) };
    let r = layout.tile(tiled, linear);
    r.map_or(-1, |n| n as i32)
}

pub fn run() -> String {
    let mut out = String::new();
    let base = unsafe { alloc_zeroed(Shape::from_size_align(16, 8).unwrap()) };
    let b = Buffer { base, size: 16 };
    out += &format!("{:?} {:?}\n", upload(&b, 2, &[1, 2, 3]), upload(&b, 15, &[1, 2, 3]));
    out += &format!("{:?}\n", unsafe { slice::from_raw_parts(base, 16) });
    let line = [7u8, 8, 9];
    let layout = Layout { step: 5 };
    out += &format!("{} {}\n", tile_into(&layout, base, 16, line.as_ptr(), 3), tile_into(&layout, base, 15, line.as_ptr(), 3));
    out += &format!("{:?}\n", unsafe { slice::from_raw_parts(base, 16) });
    out
}
