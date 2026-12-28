// A function of C that a macro declares by the name it is given, and gives as a value: the body where that
// stands says only the name, and all that the crate declares have one prefix in C, as ring's have.
use std::num::NonZeroUsize;

unsafe extern "C" {
    #[link_name = "memcmp"]
    fn cmp(a: *const u8, b: *const u8, len: usize) -> i32;
}

macro_rules! given_to_c {
    ($cpu:ty => $f:ident, $state:expr, $data:expr) => {{
        unsafe extern "C" {
            #[link_name = concat!("mem", stringify!($f))]
            fn $f(to: *mut [u32; 2], from: *const [u8; 4], len: NonZeroUsize);
        }
        unsafe { through::<$cpu>($state, $data, $f) }
    }};
}

unsafe fn through<Cpu>(state: &mut [u32; 2], data: &[u8; 4], f: unsafe extern "C" fn(*mut [u32; 2], *const [u8; 4], NonZeroUsize)) {
    if let Some(len) = NonZeroUsize::new(data.len()) {
        unsafe { f(state, data, len) }
    }
}

fn copied(state: &mut [u32; 2], data: &[u8; 4], other: bool) {
    if other { given_to_c!(u8 => pcpy, state, data) } else { given_to_c!(() => cpy, state, data) }
}

fn main() {
    let mut state = [1u32, 2];
    copied(&mut state, &[4, 3, 2, 1], false);
    println!("{state:x?}");
    copied(&mut state, &[9, 9, 0, 9], true);
    let (one, same) = ([1u8, 2], [1u8, 2]);
    println!("{state:x?} {}", unsafe { cmp(one.as_ptr(), same.as_ptr(), 2) });
}
