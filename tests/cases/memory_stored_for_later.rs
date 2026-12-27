//! A slice made from an address is lent as a copy, which is written back after the call. A function that may store the slice
//! somewhere would leave the copy there, and what is written through it later would be lost: each such call is a gap. The slice
//! can be stored only where its lifetime is written a second time, or is the `impl`'s or `'static`.
//@ gap: pushed: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_writer: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_ended: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_field: call to core::slice::raw::from_raw_parts_mut
//@ gap: replaced: call to core::slice::raw::from_raw_parts_mut
//@ gap: swapped: call to core::slice::raw::from_raw_parts_mut
//@ gap: inserted: call to core::slice::raw::from_raw_parts_mut
//@ gap: extended: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_cell: call to core::slice::raw::from_raw_parts_mut
//@ gap: sent: call to core::slice::raw::from_raw_parts_mut
//@ gap: outlived: call to core::slice::raw::from_raw_parts_mut
//@ gap: by_bound: call to core::slice::raw::from_raw_parts_mut
//@ gap: spawned: call to core::slice::raw::from_raw_parts_mut
use std::cell::Cell;
use std::collections::HashMap;
use std::io::BufWriter;
use std::slice::from_raw_parts_mut;
use std::sync::mpsc::{Sender, channel};

type Lent<'a> = &'a mut [u8];

// Keeps the function itself out of the program, by a gap that has nothing to do with slices.
macro_rules! kept_out {
    () => {
        let _ = std::ptr::null::<u8>().align_offset(8);
    };
}

struct Kept<'a> {
    one: Lent<'a>,
}
impl<'a> Kept<'a> {
    fn put(&mut self, b: Lent<'a>) {
        kept_out!();
        self.one = b;
    }
}

struct Ended<'a> {
    held: Lent<'a>,
}
impl Drop for Ended<'_> {
    fn drop(&mut self) {
        println!("end of {}", self.held.len());
    }
}

fn do_push<'a>(all: &mut Vec<Lent<'a>>, b: Lent<'a>) {
    kept_out!();
    all.push(b);
}
fn pushed(p: *mut u8, all: &mut Vec<Lent>) {
    do_push(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_writer<'a>(w: &mut Option<BufWriter<Lent<'a>>>, b: Lent<'a>) {
    kept_out!();
    *w = Some(BufWriter::new(b));
}
fn in_writer(p: *mut u8, w: &mut Option<BufWriter<Lent>>) {
    do_writer(w, unsafe { from_raw_parts_mut(p, 4) });
}

// What is written over has an end of its own, which runs first.
fn do_ended<'a>(e: &mut Ended<'a>, b: Lent<'a>) {
    kept_out!();
    *e = Ended { held: b };
}
fn in_ended(p: *mut u8, e: &mut Ended) {
    do_ended(e, unsafe { from_raw_parts_mut(p, 4) });
}

fn in_field(p: *mut u8, k: &mut Kept) {
    k.put(unsafe { from_raw_parts_mut(p, 4) });
}

fn do_replace<'a>(k: &mut Kept<'a>, b: Lent<'a>) -> usize {
    kept_out!();
    std::mem::replace(&mut k.one, b).len()
}
fn replaced(p: *mut u8, k: &mut Kept) -> usize {
    do_replace(k, unsafe { from_raw_parts_mut(p, 4) })
}

fn do_swap<'a>(k: &mut Kept<'a>, mut b: Lent<'a>) {
    kept_out!();
    std::mem::swap(&mut k.one, &mut b);
}
fn swapped(p: *mut u8, k: &mut Kept) {
    do_swap(k, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_insert<'a>(m: &mut HashMap<u8, Lent<'a>>, b: Lent<'a>) {
    kept_out!();
    m.insert(1, b);
}
fn inserted(p: *mut u8, m: &mut HashMap<u8, Lent>) {
    do_insert(m, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_extend<'a>(all: &mut Vec<&'a mut u8>, b: Lent<'a>) {
    kept_out!();
    all.extend(b.iter_mut());
}
fn extended(p: *mut u8, all: &mut Vec<&mut u8>) {
    do_extend(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_set<'a>(c: &Cell<Option<Lent<'a>>>, b: Lent<'a>) {
    kept_out!();
    c.set(Some(b));
}
fn in_cell(p: *mut u8, c: &Cell<Option<Lent>>) {
    do_set(c, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_send<'a>(tx: &Sender<Lent<'a>>, b: Lent<'a>) {
    kept_out!();
    let _ = tx.send(b);
}
fn sent(p: *mut u8, tx: &Sender<Lent>) {
    do_send(tx, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_outlive<'a, 'b: 'a>(all: &mut Vec<Lent<'a>>, b: Lent<'b>) {
    kept_out!();
    all.push(b);
}
fn outlived(p: *mut u8, all: &mut Vec<Lent>) {
    do_outlive(all, unsafe { from_raw_parts_mut(p, 4) });
}

// The lifetime is written once among the parameters and once in a bound.
fn do_bound<'a, E: Extend<&'a mut [u8]>>(all: &mut E, b: &'a mut [u8]) {
    kept_out!();
    all.extend(Some(b));
}
fn by_bound(p: *mut u8, all: &mut Vec<Lent>) {
    do_bound(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_spawn(b: &'static mut [u8]) {
    kept_out!();
    std::thread::spawn(move || b[0] = 9).join().unwrap();
}
fn spawned(p: *mut u8) {
    do_spawn(unsafe { from_raw_parts_mut(p, 4) });
}

// These two can store nothing: what they are lent is written back.
fn fill(b: &mut [u8], with: u8) {
    for one in b.iter_mut() {
        *one = with;
    }
}
fn count_up<'a>(b: &'a mut [u8], seen: &mut Vec<usize>) {
    for i in 0..b.len() {
        b[i] += i as u8;
    }
    seen.push(b.len());
}
fn filled(p: *mut u8) -> usize {
    let mut seen = Vec::new();
    fill(unsafe { from_raw_parts_mut(p, 4) }, 5);
    count_up(unsafe { from_raw_parts_mut(p, 3) }, &mut seen);
    seen.len()
}

fn main() {
    let mut data = [0u8; 8];
    let p = data.as_mut_ptr();
    println!("{}", filled(p));
    pushed(p, &mut Vec::new());
    in_writer(p, &mut None);
    in_ended(p, &mut Ended { held: &mut [] });
    let mut k = Kept { one: &mut [] };
    in_field(p, &mut k);
    println!("{}", replaced(p, &mut k));
    swapped(p, &mut k);
    inserted(p, &mut HashMap::new());
    extended(p, &mut Vec::new());
    in_cell(p, &Cell::new(None));
    let (tx, _rx) = channel();
    sent(p, &tx);
    outlived(p, &mut Vec::new());
    by_bound(p, &mut Vec::new());
    spawned(p);
    println!("{:?}", data);
}
