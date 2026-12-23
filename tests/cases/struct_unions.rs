// A union of C structs, as `XEvent`: what one member wrote, another reads at C's offsets.
use std::os::raw::{c_char, c_int, c_long, c_short, c_uint, c_ulong};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Any {
    pub type_: c_int,
    pub serial: c_ulong,
    pub send_event: c_int,
    pub window: c_ulong,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Key {
    pub type_: c_int,
    pub serial: c_ulong,
    pub send_event: c_int,
    pub window: c_ulong,
    pub x: c_int,
    pub y: c_int,
    pub state: c_uint,
    pub short: c_short,
    pub letter: c_char,
    pub same: c_char,
    pub ratio: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Data {
    pub longs: [c_long; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub type_: c_int,
    pub serial: c_ulong,
    pub format: c_int,
    pub data: Data,
    pub bytes: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union Event {
    pub type_: c_int,
    pub any: Any,
    pub key: Key,
    pub message: Message,
    pub pad: [c_long; 24],
}

impl From<Key> for Event {
    fn from(key: Key) -> Event {
        Event { key }
    }
}

impl AsRef<Any> for Event {
    fn as_ref(&self) -> &Any {
        unsafe { &self.any }
    }
}

// Only bytes that are set: C leaves a struct's padding as it finds it.
fn show(event: &Event) {
    unsafe {
        let pad = event.pad;
        println!("{} {} {} {} {}", event.type_, pad[0] as u32, pad[1], pad[2] as u32, pad[3]);
        println!("{} {} {}", pad[4], pad[5], pad[6] as u32);
    }
}

fn main() {
    let key = Key { type_: 2, serial: 77, send_event: -1, window: 1 << 40, x: -5, y: 6, state: 0x8000_0001, short: -2, letter: -3, same: 1, ratio: 1.5 };
    let mut event = Event::from(key);
    show(&event);
    let any: &Any = event.as_ref();
    println!("{} {} {} {}", any.type_, any.serial, any.send_event, any.window);
    let back = unsafe { event.key };
    println!("{} {} {} {} {} {} {}", back.x, back.y, back.state, back.short, back.letter, back.same, back.ratio);
    event.type_ = -9;
    show(&event);
    event.message = Message { type_: 33, serial: 4, format: 32, data: Data { longs: [-1, 2, 3] }, bytes: [9, 8, 7, 6] };
    show(&event);
    unsafe {
        println!("{} {}", event.message.data.longs[0], event.message.bytes[3]);
        println!("{} {}", event.key.x, event.key.ratio > 0.0);
    }
    let zeroed: Event = unsafe { std::mem::zeroed() };
    unsafe { println!("{} {} {}", zeroed.pad[0], zeroed.pad[5], zeroed.pad[23]) };
    let padded = Event { pad: [7; 24] };
    show(&padded);
    unsafe { println!("{}", padded.pad[23]) };
}
