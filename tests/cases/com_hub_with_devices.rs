// A leaked object with an array of objects inside, each pointing back at it, as an input library has them.
use std::sync::{Condvar, Mutex};
use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
struct Object { vtable: &'static Table, hub: *const Hub }
#[repr(transparent)]
struct Table([*const (); 2]);
unsafe impl Sync for Table {}
#[repr(C)]
#[derive(Default)]
struct Info { size: u32, vendor: u16, usage: [u16; 2], id: [u8; 32], rest: [u64; 3] }
#[repr(C)]
pub struct Device { vtable: &'static Table, hub: *const Hub, index: usize, info: Info }
trait Source: Send { fn read(&mut self, at: usize) -> u32; }
struct Counter(u32);
impl Source for Counter { fn read(&mut self, at: usize) -> u32 { self.0 += 1; self.0 * 10 + at as u32 } }
#[derive(Default)]
struct State { seen: Vec<u32>, running: Vec<u64> }
pub struct Hub { object: Object, devices: [Device; 3], source: Mutex<Box<dyn Source>>, one: bool, state: Mutex<State>, polls: AtomicU32, returned: Condvar }
unsafe impl Send for Hub {}
unsafe impl Sync for Hub {}

impl Device {
    fn new(index: usize) -> Device {
        let mut id = [0; 32];
        id[..3].copy_from_slice(b"hub");
        id[31] = index as u8 + 1;
        let info = Info { size: size_of::<Info>() as u32, id, vendor: 7, ..Default::default() };
        Device { vtable: &DEVICE, hub: std::ptr::null(), index, info }
    }
    fn hub(&self) -> &'static Hub { unsafe { &*self.hub } }
}
impl Hub {
    fn new(source: Box<dyn Source>, one: bool) -> &'static Hub {
        let hub = Box::into_raw(Box::new(Hub {
            object: Object { vtable: &INPUT, hub: std::ptr::null() },
            devices: std::array::from_fn(Device::new),
            source: Mutex::new(source), one, state: Mutex::new(State::default()), polls: AtomicU32::new(0), returned: Condvar::new(),
        }));
        unsafe {
            (*hub).object.hub = hub;
            for device in &mut (*hub).devices { device.hub = hub; }
            &*hub
        }
    }
    fn poll(&self) {
        let read: [u32; 3] = { let mut source = self.source.lock().unwrap(); std::array::from_fn(|at| source.read(at)) };
        self.polls.fetch_add(1, Ordering::Relaxed);
        self.state.lock().unwrap().update(&self.devices, read);
        self.returned.notify_all();
    }
    fn index(&self, device: *const Device) -> Option<usize> { self.devices.iter().position(|d| std::ptr::eq(d, device)) }
}
impl State {
    fn update(&mut self, devices: &[Device; 3], read: [u32; 3]) {
        for (at, r) in read.into_iter().enumerate() { self.seen.push(r + devices[at].info.vendor as u32); }
        self.running.push(devices.len() as u64);
    }
}
extern "C" fn device_index(this: *const Device) -> u32 { unsafe { &*this }.index as u32 + unsafe { &*this }.hub().polls.load(Ordering::Relaxed) * 100 }
extern "C" fn find(this: *const Object, id: *const [u8; 32]) -> *const Device {
    let id = unsafe { &*id };
    match unsafe { &*(*this).hub }.devices.iter().find(|d| d.info.id == *id) { Some(d) => d as *const Device, None => std::ptr::null() }
}
static INPUT: Table = Table([find as *const (), std::ptr::null()]);
static DEVICE: Table = Table([device_index as *const (), std::ptr::null()]);

fn main() {
    let hub = Hub::new(Box::new(Counter(0)), true);
    hub.poll();
    hub.poll();
    let state = hub.state.lock().unwrap();
    println!("{:?} {:?} {}", state.seen, state.running, hub.one);
    drop(state);
    let this: *const Object = &hub.object;
    let mut id = [0u8; 32];
    id[..3].copy_from_slice(b"hub");
    for last in [2u8, 9] {
        id[31] = last;
        let found = find(this, id.as_ptr().cast());
        println!("{} {:?}", found.is_null(), hub.index(found));
        if !found.is_null() { println!("{}", device_index(found)); }
    }
}
