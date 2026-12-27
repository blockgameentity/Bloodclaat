// A block that others poll, in a box of the object that owns it: its address goes out before the object is made raw.
use std::sync::Mutex;

pub struct Hub {
    most: u32,
    active: Mutex<u32>,
}

#[repr(C)]
pub struct Status {
    submitted: u32,
    completed: u32,
    reserved: u32,
    result: i32,
}

pub struct Filter {
    past: Vec<f32>,
}

impl Filter {
    fn process(&mut self, input: &[f32], output: &mut [f32], gain: f32) {
        for (n, x) in input.iter().enumerate() {
            let old = self.past[n % self.past.len()];
            output[n] = (x + old) * gain;
        }
        let kept = self.past.len();
        self.past.clear();
        self.past.extend_from_slice(&input[input.len() - kept..]);
    }
}

pub struct Stream {
    hub: *mut Hub,
    frames: u32,
    status: Box<Status>,
    filter: Option<Filter>,
}

pub extern "C" fn activate(hub: *mut Hub, frames: u32, taps: u32, stream: *mut *mut Stream, status: *mut *const Status) -> i32 {
    if hub.is_null() || stream.is_null() || status.is_null() {
        return -1;
    }
    let filter = if taps > 0 { Some(Filter { past: vec![1.0; taps as usize] }) } else { None };
    {
        let hub = unsafe { &*hub };
        let mut active = hub.active.lock().unwrap();
        if *active >= hub.most {
            return -2;
        }
        *active += 1;
    }
    let new = Box::new(Stream { hub, frames, status: Box::new(Status { submitted: 0, completed: 0, reserved: 0, result: 5 }), filter });
    unsafe {
        status.write(&*new.status);
        stream.write(Box::into_raw(new));
    }
    0
}

pub extern "C" fn submit(stream: *mut Stream, input: *const f32, output: *mut f32, ticket: *mut u32) -> i32 {
    if stream.is_null() {
        return -1;
    }
    let stream = unsafe { &mut *stream };
    let samples = stream.frames as usize;
    if !input.is_null()
        && let Some(filter) = stream.filter.as_mut()
    {
        let (input, output) = unsafe { (std::slice::from_raw_parts(input, samples), std::slice::from_raw_parts_mut(output, samples)) };
        filter.process(input, output, 0.5);
    } else {
        unsafe { std::ptr::write_bytes(output, 0, samples) };
    }
    let status = &mut *stream.status;
    let next = status.submitted.wrapping_add(1);
    unsafe {
        std::ptr::write_volatile(&mut status.submitted, next);
        std::ptr::write_volatile(&mut status.result, 0);
        std::ptr::write_volatile(&mut status.completed, next);
    }
    if !ticket.is_null() {
        unsafe { ticket.write(next) };
    }
    0
}

pub extern "C" fn deactivate(stream: *mut Stream) -> i32 {
    if stream.is_null() {
        return -1;
    }
    let stream = unsafe { Box::from_raw(stream) };
    let hub = unsafe { &*stream.hub };
    *hub.active.lock().unwrap() -= 1;
    0
}

fn main() {
    let hub = Box::into_raw(Box::new(Hub { most: 2, active: Mutex::new(0) }));
    let streams: Vec<*mut *mut Stream> = (0..3).map(|_| Box::into_raw(Box::new(std::ptr::null_mut::<Stream>()))).collect();
    let blocks: Vec<*mut *const Status> = (0..3).map(|_| Box::into_raw(Box::new(std::ptr::null::<Status>()))).collect();
    let ticket = Box::into_raw(Box::new(0u32));
    let input = [1.0f32, 2.0, 3.0, 4.0];
    let mut output = vec![9.0f32; 4];
    let (input, output) = (input.as_ptr(), output.as_mut_ptr());
    unsafe {
        for n in 0..3 {
            println!("activate {}", activate(hub, 4, if n == 0 { 2 } else { 0 }, streams[n], blocks[n]));
        }
        let (first, second) = (*streams[0], *streams[1]);
        let (seen, other) = (*blocks[0], *blocks[1]);
        println!("{} {}", (*seen).result, (*streams[2]).is_null());
        for _ in 0..2 {
            submit(first, input, output, ticket);
            let out = std::slice::from_raw_parts(output, 4);
            println!("{} {:?}", *ticket, out);
        }
        submit(second, input, output, std::ptr::null_mut());
        println!("{:?}", std::slice::from_raw_parts(output, 4));
        println!("{} {} {} {}", (*seen).submitted, (*seen).completed, (*seen).reserved, (*seen).result);
        println!("{} {}", (*other).submitted, (*other).result);
        println!("{} {}", deactivate(first), *(*hub).active.lock().unwrap());
        println!("{} {}", activate(hub, 4, 1, streams[0], blocks[0]), (*(*blocks[0])).submitted);
        deactivate(second);
        deactivate(*streams[0]);
        println!("{}", *(*hub).active.lock().unwrap());
    }
}
