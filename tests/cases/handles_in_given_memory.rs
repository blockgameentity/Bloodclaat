//! A struct with parts C layout does not fix, written into the middle of a block the program
//! allocates, reached through pointers, and freed with the block by its start.

use std::alloc::{alloc, dealloc, realloc, Layout};

#[repr(C)]
struct Cursor {
    at: u64,
    step: u32,
}

#[repr(C)]
struct State {
    cursor: Cursor,
    total: u64,
    label: Option<&'static str>,
    seen: [u16; 4],
}

impl State {
    fn new(step: u32) -> State {
        State { cursor: Cursor { at: 0, step }, total: 0, label: None, seen: [0; 4] }
    }

    fn feed(&mut self, value: u64) {
        self.cursor.at += self.cursor.step as u64;
        self.total += value;
        self.seen[(value % 4) as usize] += 1;
    }
}

const SIZE: usize = 4096;
const AT: usize = 512;

#[derive(Clone, Copy)]
struct Stream {
    block: *mut u8,
    state: *mut State,
}

struct Keeper<'a> {
    state: &'a mut State,
}

/// A reborrow of the pointer, answered: the address again.
fn state_of(stream: Stream) -> &'static mut State {
    // SAFETY: a stream that is open.
    unsafe { &mut *stream.state }
}

fn open(step: u32) -> Stream {
    let layout = Layout::from_size_align(SIZE, 64).unwrap();
    // SAFETY: the layout has a size, and the state lies within the block.
    unsafe {
        let block = alloc(layout);
        let state = block.add(AT).cast::<State>();
        let mut made = State::new(step);
        made.label = Some("open");
        state.write(made);
        Stream { block, state }
    }
}

fn feed(stream: Stream, value: u64) {
    // SAFETY: a stream that is open.
    let state = unsafe { &mut *stream.state };
    state.feed(value);
}

fn report(stream: Stream) {
    // SAFETY: a stream that is open.
    unsafe {
        println!("{} {} {:?} {:?}", (*stream.state).cursor.at, (*stream.state).total, (*stream.state).label, (*stream.state).seen);
    }
}

fn close(stream: Stream) {
    let layout = Layout::from_size_align(SIZE, 64).unwrap();
    // SAFETY: the block `open` made, not used again.
    unsafe { dealloc(stream.block, layout) };
}

fn main() {
    let one = open(1);
    let two = open(10);
    feed(one, 3);
    feed(two, 5);
    feed(one, 6);
    report(one);
    report(two);
    close(one);
    feed(two, 7);
    report(two);
    let again = Keeper { state: unsafe { &mut *two.state } };
    again.state.feed(2);
    state_of(two).feed(4);
    let mut sum = 0;
    for i in 0..10_000 {
        let stream = open(2);
        feed(stream, i);
        // SAFETY: open.
        sum += unsafe { (*stream.state).total };
        close(stream);
    }
    println!("{sum}");
    report(two);
    // A method on the whole struct, through a local that holds the borrow and directly.
    // SAFETY: open.
    unsafe {
        let state = &mut *two.state;
        state.feed(9);
        (*two.state).feed(11);
    }
    report(two);
    // SAFETY: the block moves with what is in it, and is not used by its old address again.
    unsafe {
        let layout = Layout::from_size_align(SIZE, 64).unwrap();
        let block = realloc(two.block, layout, SIZE * 2);
        let moved = Stream { block, state: block.add(AT).cast::<State>() };
        feed(moved, 1);
        report(moved);
        dealloc(block, Layout::from_size_align(SIZE * 2, 64).unwrap());
    }
}
