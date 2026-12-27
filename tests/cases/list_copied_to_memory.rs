//! Items of a list copied into memory by address: structs, a type parameter, behind a lock, from a part on, and with `copy`.
use std::sync::Mutex;
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Key {
    code: u32,
    down: bool,
    at: u64,
}
enum Value {
    Keys(Vec<Key>),
    None,
}
struct Reading {
    value: Value,
}

fn key_state(r: &Reading, count: u32, out: *mut Key) -> u32 {
    let Value::Keys(keys) = &r.value else {
        return 0;
    };
    let n = keys.len().min(count as usize);
    unsafe { std::ptr::copy_nonoverlapping(keys.as_ptr(), out, n) };
    n as u32
}
trait Unit: Copy + Default {
    fn from_u32(v: u32) -> Self;
}
impl Unit for u8 {
    fn from_u32(v: u32) -> u8 {
        v as u8
    }
}
impl Unit for u16 {
    fn from_u32(v: u32) -> u16 {
        v as u16
    }
}
fn name_list<T: Unit>(n: u32, list: *mut T) -> usize {
    let mut text: Vec<T> = vec![];
    for i in 0..n {
        text.push(T::from_u32(65 + i));
    }
    text.push(T::default());
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), list, text.len()) };
    text.len()
}
fn result(state: &Mutex<(Option<u32>, Vec<u8>)>, to: *mut u8) {
    unsafe {
        let state = state.lock().unwrap();
        to.copy_from(state.1.as_ptr(), state.1.len());
    }
}
fn part(text: &[u16], start: usize, n: usize, to: *mut u16) {
    unsafe {
        std::ptr::copy_nonoverlapping(text[start..].as_ptr(), to, n);
        *to.add(n) = 0;
    }
}
fn measured<T: Unit>(n: u32, list: *mut u8) -> usize {
    let mut text: Vec<T> = vec![];
    for i in 0..n {
        text.push(T::from_u32(97 + i));
    }
    let list = list.cast::<T>();
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), list, text.len()) };
    text.len() * std::mem::size_of::<T>()
}
// Within one block of memory `copy` allows an overlap; the list is read whole first.
fn later(keys: &[Key], from: usize, to: *mut Key) {
    unsafe { std::ptr::copy(keys.as_ptr().add(from), to, keys.len() - from) };
}
fn main() {
    let mut keys = [Key::default(); 4];
    let r = Reading {
        value: Value::Keys(vec![
            Key {
                code: 1,
                down: true,
                at: 9,
            },
            Key {
                code: 2,
                down: false,
                at: 8,
            },
            Key {
                code: 3,
                down: true,
                at: 7,
            },
        ]),
    };
    println!("{} {:?}", key_state(&r, 2, keys.as_mut_ptr()), keys);
    println!(
        "{}",
        key_state(&Reading { value: Value::None }, 2, keys.as_mut_ptr())
    );
    let mut a = [9u8; 6];
    let mut b = [9u16; 6];
    println!("{} {:?}", name_list(3, a.as_mut_ptr()), a);
    println!("{} {:?}", name_list(2, b.as_mut_ptr()), b);
    result(&Mutex::new((None, vec![7, 6])), a.as_mut_ptr());
    part(&[1, 2, 3, 4], 1, 2, b.as_mut_ptr());
    println!("{:?} {:?}", a, b);
    println!("{} {:?}", measured::<u16>(2, b.as_mut_ptr().cast()), b);
    println!("{} {:?}", measured::<u8>(2, a.as_mut_ptr()), a);
    if let Value::Keys(k) = &r.value {
        later(k, 1, keys.as_mut_ptr());
    }
    println!("{:?}", keys);
}
