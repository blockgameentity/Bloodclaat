// The arguments of a program as C has them: texts given away for good, in a leaked list that ends with a null, both reached
// through cells whose addresses C is given.
use std::cell::UnsafeCell;
use std::ffi::{c_char, CStr, CString};
use std::sync::OnceLock;

struct Argv {
    count: UnsafeCell<i32>,
    list: UnsafeCell<*mut *mut c_char>,
}
unsafe impl Send for Argv {}
unsafe impl Sync for Argv {}

fn made(program: &str, args: &[String]) -> Argv {
    let list: Vec<*mut c_char> = std::iter::once(program)
        .chain(args.iter().map(String::as_str))
        .filter_map(|a| CString::new(a).ok())
        .map(CString::into_raw)
        .collect();
    let count = list.len() as i32;
    let list: Box<[*mut c_char]> = list.into_iter().chain(Some(std::ptr::null_mut())).collect();
    Argv { count: count.into(), list: Box::leak(list).as_mut_ptr().into() }
}

fn argv() -> &'static Argv {
    static ARGV: OnceLock<Argv> = OnceLock::new();
    ARGV.get_or_init(|| made("kept", &["x".to_string(), "with\0nul".to_string(), "three".to_string()]))
}

extern "C" fn argc_at() -> *mut i32 {
    argv().count.get()
}
extern "C" fn argv_at() -> *mut *mut *mut c_char {
    argv().list.get()
}

struct Gauge {
    now: UnsafeCell<u32>,
    most: UnsafeCell<f64>,
}

impl Gauge {
    fn add(&self, n: u32) -> u32 {
        unsafe {
            *self.now.get() += n;
            let most = self.most.get();
            if f64::from(*self.now.get()) > *most {
                *most = f64::from(*self.now.get());
            }
            *self.now.get()
        }
    }
}

fn main() {
    unsafe {
        let list = *argv_at();
        for n in 0..*argc_at() as usize {
            println!("{:?}", CStr::from_ptr(*list.add(n)));
        }
        println!("{}", (*list.add(*argc_at() as usize)).is_null());
        // As a C runtime does that takes an argument off.
        *argc_at() -= 1;
        *argv_at() = list.add(1);
        **list.add(1) = b'X' as c_char;
        println!("{} {:?} {}", *argc_at(), CStr::from_ptr(**argv_at()), argc_at() == argv().count.get());
        let back = CString::from_raw(*list);
        println!("{back:?} {}", back.as_bytes().len());
    }
    let gauge = Gauge { now: UnsafeCell::new(3), most: UnsafeCell::new(4.5) };
    println!("{} {}", gauge.add(1), gauge.add(6));
    println!("{} {}", gauge.now.into_inner(), gauge.most.into_inner());
}
