// What x11rb asks beside: an empty path, and a `Default` over a long array.
use std::path::PathBuf;

#[derive(Debug, Default)]
struct Keys {
    device: u8,
    keys: [u8; 32],
}

// Padding of a C struct: a transparent wrapper of `MaybeUninit`, a `T` in the translation.
#[repr(transparent)]
#[derive(Clone, Copy)]
struct Padding<T: Copy>(std::mem::MaybeUninit<T>);

impl<T: Copy + Default> Default for Padding<T> {
    fn default() -> Self {
        Self(std::mem::MaybeUninit::new(T::default()))
    }
}

#[repr(C)]
struct Frame {
    id: u32,
    pad: Padding<u8>,
    spare: Padding<[i32; 5]>,
}

impl Default for Frame {
    fn default() -> Self {
        Frame { id: 7, pad: Padding::default(), spare: Padding::default() }
    }
}

fn home(set: Option<&str>) -> PathBuf {
    let mut path = match set {
        Some(home) => PathBuf::from(home),
        None => PathBuf::new(),
    };
    path.push(".Xdefaults");
    path
}

#[derive(Debug, Default)]
struct Event<'a> {
    event: std::borrow::Cow<'a, [u8; 32]>,
}

fn main() {
    let e = Event::default();
    println!("{:?}", e.event);
    println!("{}", home(Some("/home/a")).display());
    println!("{}", home(None).display());
    println!("{}", Frame::default().id);
    let k = Keys::default();
    println!("{} {:?}", k.device, k.keys);
}
