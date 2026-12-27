//! A copy with streaming stores, called from another crate.
pub mod nt_copy {
    use std::sync::OnceLock;

    pub const NT_THRESHOLD: usize = 256;

    pub fn enabled() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| !std::env::var_os("NO_STREAMING_STORES").is_some_and(|v| v == "0"))
    }

    pub fn copy_non_temporal(dst: &mut [u8], src: &[u8]) {
        assert_eq!(dst.len(), src.len(), "copy_non_temporal length mismatch");
        if dst.len() < NT_THRESHOLD || !enabled() {
            dst.copy_from_slice(src);
            return;
        }
        #[cfg(target_arch = "x86_64")]
        {
            if std::arch::is_x86_feature_detected!("avx2") {
                unsafe { copy_avx2_nt(dst.as_mut_ptr(), src.as_ptr(), dst.len()) };
                return;
            }
        }
        dst.copy_from_slice(src);
    }

    #[target_feature(enable = "avx2")]
    unsafe fn copy_avx2_nt(mut dst: *mut u8, mut src: *const u8, mut len: usize) {
        use std::arch::x86_64::{__m256i, _mm_sfence, _mm256_loadu_si256, _mm256_stream_si256};

        // Align `dst` to a 32-byte boundary for `_mm256_stream_si256`.
        let mis = (dst as usize) & 31;
        if mis != 0 {
            let head = (32 - mis).min(len);
            // SAFETY: `head <= len`, disjoint buffers.
            unsafe { std::ptr::copy_nonoverlapping(src, dst, head) };
            dst = unsafe { dst.add(head) };
            src = unsafe { src.add(head) };
            len -= head;
        }

        while len >= 128 {
            // SAFETY: `dst` is 32-byte aligned, `len >= 128`.
            unsafe {
                let v0 = _mm256_loadu_si256(src.cast::<__m256i>());
                let v1 = _mm256_loadu_si256(src.add(32).cast::<__m256i>());
                let v2 = _mm256_loadu_si256(src.add(64).cast::<__m256i>());
                let v3 = _mm256_loadu_si256(src.add(96).cast::<__m256i>());
                _mm256_stream_si256(dst.cast::<__m256i>(), v0);
                _mm256_stream_si256(dst.add(32).cast::<__m256i>(), v1);
                _mm256_stream_si256(dst.add(64).cast::<__m256i>(), v2);
                _mm256_stream_si256(dst.add(96).cast::<__m256i>(), v3);
                dst = dst.add(128);
                src = src.add(128);
            }
            len -= 128;
        }

        while len >= 32 {
            // SAFETY: `dst` is 32-byte aligned, `len >= 32`.
            unsafe {
                let v = _mm256_loadu_si256(src.cast::<__m256i>());
                _mm256_stream_si256(dst.cast::<__m256i>(), v);
                dst = dst.add(32);
                src = src.add(32);
            }
            len -= 32;
        }

        if len > 0 {
            // SAFETY: remaining tail `< 32` bytes.
            unsafe { std::ptr::copy_nonoverlapping(src, dst, len) };
        }
        // Ensure non-temporal writes are globally visible before any GPU submit.
        _mm_sfence();
    }
}
