//! A stand-in for `bytemuck`.
/// # Safety
/// The type has no padding.
pub unsafe trait Pod: Copy + 'static {}
/// # Safety
/// All zeroes is a value of the type.
pub unsafe trait Zeroable {}

unsafe impl Pod for u8 {}
unsafe impl Pod for u16 {}
unsafe impl Pod for u32 {}
unsafe impl Pod for i32 {}
unsafe impl Pod for f32 {}
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}

pub fn cast_slice<A: Pod, B: Pod>(a: &[A]) -> &[B] {
    let bytes = std::mem::size_of_val(a);
    assert!(bytes % std::mem::size_of::<B>() == 0 && a.as_ptr() as usize % std::mem::align_of::<B>() == 0);
    unsafe { std::slice::from_raw_parts(a.as_ptr().cast(), bytes / std::mem::size_of::<B>()) }
}

pub fn bytes_of<T: Pod>(t: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts((t as *const T).cast(), std::mem::size_of::<T>()) }
}
