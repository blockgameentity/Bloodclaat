use crate::{Door, open};
use std::cell::Cell;

pub fn counted(closed: &Cell<u32>) -> u32 {
    let _door = open("counted", closed);
    closed.get()
}

pub fn part(closed: &Cell<u32>) -> u32 {
    let door = open("part", closed);
    door.size
}

fn measured(door: &Door, n: u32) -> u32 {
    println!("measure {}", door.name);
    door.size * n
}

pub fn called(closed: &Cell<u32>, n: u32) -> Option<u32> {
    let door = open("called", closed);
    if n == 0 {
        return Some(measured(&door, 1));
    }
    Some(measured(&door, n))
}

struct Down<'a>(&'a Cell<u32>);

impl Drop for Down<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

pub fn shared(left: &Cell<u32>) -> u32 {
    let _down = Down(left);
    let _twice = Down(left);
    left.get()
}

pub fn stopped(closed: &Cell<u32>, n: u32) -> Option<u32> {
    let door = open("stopped", closed);
    n.checked_sub(door.size)
}
