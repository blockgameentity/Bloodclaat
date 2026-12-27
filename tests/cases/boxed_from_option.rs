// An object that a fallible `open` answers in `Result<Option<..>>`, boxed and kept as a number for the rest of the run.
use std::sync::Mutex;

struct Slab {
    at: *mut u32,
    used: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Sizes {
    stride: u32,
    count: u32,
}

pub struct Mirror {
    sizes: Sizes,
    slab: Slab,
    name: String,
    written: u64,
}

impl Mirror {
    fn open(at: *mut u32, count: u32) -> Result<Option<Mirror>, String> {
        if at.is_null() {
            return Err(String::from("no memory"));
        }
        if count == 0 {
            return Ok(None);
        }
        let slab = Slab { at, used: Vec::new() };
        let mut mirror = Mirror { sizes: Sizes { stride: 4, count }, slab, name: format!("heap{count}"), written: 0 };
        mirror.put(0, 7);
        Ok(Some(mirror))
    }

    fn put(&mut self, slot: u32, value: u32) -> bool {
        if slot >= self.sizes.count {
            return false;
        }
        unsafe { self.slab.at.add(slot as usize).write(value) };
        self.slab.used.push(slot);
        self.written += self.sizes.stride as u64;
        true
    }

    fn told(&self) -> (String, u64) {
        (self.name.clone(), self.written)
    }
}

static MIRROR: Mutex<Option<usize>> = Mutex::new(None);

pub fn open(at: *mut u32, count: u32) -> Result<bool, String> {
    let mut held = MIRROR.lock().unwrap();
    if held.is_some() {
        return Ok(true);
    }
    match Mirror::open(at, count)? {
        Some(mirror) => {
            *held = Some(Box::into_raw(Box::new(mirror)) as usize);
            Ok(true)
        }
        None => Ok(false),
    }
}

fn mirror(at: usize) -> &'static Mirror {
    unsafe { &*(at as *const Mirror) }
}

pub fn told() -> Option<(String, u64)> {
    let held = MIRROR.lock().unwrap();
    let mirror = mirror((*held)?);
    Some(mirror.told())
}

pub fn with<T>(body: impl FnOnce(&mut Mirror) -> T) -> Option<T> {
    let held = MIRROR.lock().unwrap();
    let at = (*held)?;
    Some(body(unsafe { &mut *(at as *mut Mirror) }))
}

fn main() {
    let mut memory = vec![0u32; 4];
    let at = memory.as_mut_ptr();
    println!("{:?} {:?}", with(|m| m.put(1, 1)), told());
    println!("{:?} {:?} {:?}", open(std::ptr::null_mut(), 4), open(at, 0), open(at, 4));
    println!("{:?} {:?}", open(at, 9), told());
    println!("{:?} {:?}", with(|m| m.put(2, 5)), with(|m| m.put(4, 6)));
    println!("{:?}", with(|m| {
        m.name.push('!');
        m.slab.used.clone()
    }));
    println!("{:?} {}", told(), unsafe { *at.add(2) + *at });
}
