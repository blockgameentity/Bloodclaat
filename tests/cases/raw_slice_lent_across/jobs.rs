//! What another crate lends memory to.

/// Works through the address, and keeps nothing of it.
pub fn copy_fast(dst: &mut [u8], src: &[u8]) {
    assert_eq!(dst.len(), src.len(), "length mismatch");
    unsafe { copy_bytes(dst.as_mut_ptr(), src.as_ptr(), dst.len()) };
}

unsafe fn copy_bytes(mut dst: *mut u8, mut src: *const u8, mut len: usize) {
    while len > 0 {
        unsafe {
            *dst = *src;
            dst = dst.add(1);
            src = src.add(1);
        }
        len -= 1;
    }
}

pub struct Layout {
    pub step: usize,
}

impl Layout {
    pub fn tile(&self, tiled: &mut [u8], linear: &[u8]) -> Result<usize, String> {
        if linear.len() * self.step > tiled.len() {
            return Err("too small".to_string());
        }
        self.walk(linear, tiled);
        Ok(linear.len())
    }

    fn walk(&self, src: &[u8], dst: &mut [u8]) {
        for (i, b) in src.iter().enumerate() {
            copy_fast(&mut dst[i * self.step..i * self.step + 1], std::slice::from_ref(b));
        }
    }
}
