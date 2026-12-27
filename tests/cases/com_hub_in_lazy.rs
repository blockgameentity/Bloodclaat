// A leaked object that a `LazyLock<&'static Hub>` makes on first use: its address goes out of the static, into C and a thread.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

#[repr(C)]
pub struct Object {
    vtable: &'static Table,
    hub: *const Hub,
}
#[repr(C)]
struct Table([*const (); 1]);
unsafe impl Sync for Table {}

pub struct Hub {
    object: Object,
    names: Mutex<Vec<String>>,
    polls: AtomicU32,
}
unsafe impl Send for Hub {}
unsafe impl Sync for Hub {}

static INPUT: Table = Table([count as *const ()]);
static HUB: LazyLock<&'static Hub> = LazyLock::new(|| Hub::start("first"));
static OTHER: OnceLock<&'static Hub> = OnceLock::new();

impl Hub {
    fn new(name: &str) -> &'static Hub {
        let hub = Box::into_raw(Box::new(Hub {
            object: Object { vtable: &INPUT, hub: std::ptr::null() },
            names: Mutex::new(vec![name.to_string()]),
            polls: AtomicU32::new(0),
        }));
        unsafe {
            (*hub).object.hub = hub;
            &*hub
        }
    }

    fn start(name: &str) -> &'static Hub {
        let hub = Hub::new(name);
        hub.poll();
        std::thread::spawn(move || hub.poll()).join().unwrap();
        hub
    }

    fn poll(&self) {
        self.polls.fetch_add(1, Ordering::Relaxed);
        self.names.lock().unwrap().push(format!("n{}", self.polls.load(Ordering::Relaxed)));
    }
}

pub extern "C" fn create(out: *mut *const Object) -> i32 {
    if out.is_null() {
        return -1;
    }
    unsafe { out.write(&HUB.object) };
    0
}

fn hub(this: *const Object) -> &'static Hub {
    unsafe { &*(*this).hub }
}

extern "C" fn count(this: *const Object) -> u32 {
    let hub = hub(this);
    hub.poll();
    hub.polls.load(Ordering::Relaxed)
}

fn main() {
    let out = Box::into_raw(Box::new(std::ptr::null::<Object>()));
    println!("{} {}", create(std::ptr::null_mut()), create(out));
    let this = unsafe { *out };
    println!("{} {}", count(this), count(this));
    println!("{} {}", std::ptr::eq(hub(this), *HUB), HUB.names.lock().unwrap().join(","));
    let other = OTHER.get_or_init(|| Hub::new("other"));
    other.poll();
    println!("{} {:?}", OTHER.get().unwrap().polls.load(Ordering::Relaxed), OTHER.get().map(|h| h.names.lock().unwrap().len()));
    println!("{}", std::ptr::eq(*other, *HUB));
}
