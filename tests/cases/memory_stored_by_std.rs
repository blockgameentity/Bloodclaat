//! What std stores for a function or a closure is kept too: each of these would write to a copy later, and is a gap.
//!
//! What is taken to store nothing, by name, where the function was given something that could hold a borrow and puts another in
//! the same call: all of `core::iter` but `extend`, `core::cmp`, `core::fmt`, `core::hash`, `Index` and `IndexMut`; and any
//! `get`, `get_mut`, `contains`, `contains_key`, `remove`, `starts_with`, `ends_with`. A closure given to one of them is read, and
//! what one of them lends is followed. A call that puts a borrow only into a local is no store; giving the local on is one.
//! A function of std given by its name is taken to store nothing where nothing says it is called with a `&mut [T]`, its type
//! arguments name no slice or parameter, and its path none of `::slice::`, `utf8` and `::Read::`.
//@ gap: push: call to core::slice::raw::from_raw_parts_mut
//@ gap: put: call to core::slice::raw::from_raw_parts_mut
//@ gap: replaced: call to core::slice::raw::from_raw_parts_mut
//@ gap: swapped: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_cell: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_ref_cell: call to core::slice::raw::from_raw_parts_mut
//@ gap: written: call to core::slice::raw::from_raw_parts_mut
//@ gap: inserted: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_option: call to core::slice::raw::from_raw_parts_mut
//@ gap: sent: call to core::slice::raw::from_raw_parts_mut
//@ gap: address: call to core::slice::raw::from_raw_parts_mut
//@ gap: non_null: call to core::slice::raw::from_raw_parts_mut
//@ gap: read_later: call to core::slice::raw::from_raw_parts_mut
//@ gap: item_put: call to core::slice::raw::from_raw_parts_mut
//@ gap: items_listed: call to core::slice::raw::from_raw_parts_mut
//@ gap: walk_kept: call to core::slice::raw::from_raw_parts_mut
//@ gap: captured: call to core::slice::raw::from_raw_parts_mut
//@ gap: taken_apart: call to core::slice::raw::from_raw_parts_mut
//@ gap: spawned: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_writer: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_ended: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_cursor: call to core::slice::raw::from_raw_parts_mut
//@ gap: in_once: call to core::slice::raw::from_raw_parts_mut
//@ gap: push_named: call to core::slice::raw::from_raw_parts_mut
//@ gap: replace_named: call to core::slice::raw::from_raw_parts_mut
//@ gap: set_named: call to core::slice::raw::from_raw_parts_mut
//@ gap: insert_named: call to core::slice::raw::from_raw_parts_mut
//@ gap: send_named: call to core::slice::raw::from_raw_parts_mut
//@ gap: write_named: call to core::slice::raw::from_raw_parts_mut
//@ gap: from_named: call to core::slice::raw::from_raw_parts_mut
use std::cell::{Cell, OnceCell, RefCell};
use std::io::{BufWriter, Cursor};
use std::ptr::NonNull;
use std::slice::from_raw_parts_mut;
use std::sync::mpsc::{Sender, channel};

// Blood itself refuses a list that slices are put into, so what stores one is kept out by a gap that has nothing to do with it.
macro_rules! kept_out {
    () => {
        let _ = std::ptr::null::<u64>().align_offset(64);
    };
}

type Lent<'a> = &'a mut [u8];

struct Kept<'a> {
    one: Lent<'a>,
}

fn do_push<'a>(all: &mut Vec<Lent<'a>>, b: Lent<'a>) {
    kept_out!();
    all.push(b);
}
fn push(p: *mut u8, all: &mut Vec<Lent>) {
    do_push(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_put<'a>(k: &mut Kept<'a>, b: Lent<'a>) {
    kept_out!();
    k.one = b;
}
fn put(p: *mut u8, k: &mut Kept) {
    do_put(k, unsafe { from_raw_parts_mut(p, 4) });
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

fn do_set<'a>(c: &Cell<Option<Lent<'a>>>, b: Lent<'a>) {
    kept_out!();
    c.set(Some(b));
}
fn in_cell(p: *mut u8, c: &Cell<Option<Lent>>) {
    do_set(c, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_ref_cell<'a>(c: &RefCell<Vec<Lent<'a>>>, b: Lent<'a>) -> usize {
    kept_out!();
    c.replace(vec![b]).len()
}
fn in_ref_cell(p: *mut u8, c: &RefCell<Vec<Lent>>) -> usize {
    do_ref_cell(c, unsafe { from_raw_parts_mut(p, 4) })
}

fn do_write<'a>(to: *mut Option<Lent<'a>>, b: Lent<'a>) {
    kept_out!();
    unsafe { std::ptr::write(to, Some(b)) }
}
fn written(p: *mut u8, to: *mut Option<Lent>) {
    do_write(to, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_insert<'a>(o: &mut Option<Lent<'a>>, b: Lent<'a>) {
    kept_out!();
    o.insert(b)[0] = 1;
}
fn inserted(p: *mut u8, o: &mut Option<Lent>) {
    do_insert(o, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_option<'a>(o: &mut Option<Lent<'a>>, b: Lent<'a>) -> bool {
    kept_out!();
    o.replace(b).is_some()
}
fn in_option(p: *mut u8, o: &mut Option<Lent>) -> bool {
    do_option(o, unsafe { from_raw_parts_mut(p, 4) })
}

fn do_send<'a>(tx: &Sender<Lent<'a>>, b: Lent<'a>) -> bool {
    kept_out!();
    tx.send(b).is_ok()
}
fn sent(p: *mut u8, tx: &Sender<Lent>) -> bool {
    do_send(tx, unsafe { from_raw_parts_mut(p, 4) })
}

fn do_address(c: &Cell<*mut u8>, b: &mut [u8]) {
    kept_out!();
    c.set(b.as_mut_ptr());
}
fn address(p: *mut u8, c: &Cell<*mut u8>) {
    do_address(c, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_non_null(all: &mut Vec<NonNull<[u8]>>, b: &mut [u8]) {
    kept_out!();
    all.push(NonNull::from(b));
}
fn non_null(p: *mut u8, all: &mut Vec<NonNull<[u8]>>) {
    do_non_null(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_read_later<'a>(all: &mut Vec<&'a [u8]>, b: Lent<'a>) {
    kept_out!();
    b[0] = 2;
    all.push(b);
}
fn read_later(p: *mut u8, all: &mut Vec<&[u8]>) {
    do_read_later(all, unsafe { from_raw_parts_mut(p, 4) });
}

// What `get_mut` and `iter_mut` lend of the slice is followed like the slice.
fn do_item<'a>(slot: &mut Option<&'a mut u8>, b: Lent<'a>) {
    kept_out!();
    *slot = b.get_mut(1);
}
fn item_put(p: *mut u8, slot: &mut Option<&mut u8>) {
    do_item(slot, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_items<'a>(all: &mut Vec<&'a mut u8>, b: Lent<'a>) {
    kept_out!();
    all.extend(b.iter_mut());
}
fn items_listed(p: *mut u8, all: &mut Vec<&mut u8>) {
    do_items(all, unsafe { from_raw_parts_mut(p, 4) });
}

struct Walk<'a> {
    rest: std::slice::IterMut<'a, u8>,
}
fn do_walk<'a>(k: &mut Walk<'a>, b: Lent<'a>) {
    kept_out!();
    k.rest = b.iter_mut();
}
fn walk_kept(p: *mut u8, k: &mut Walk) {
    do_walk(k, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_capture<'a>(all: &mut Vec<&'a mut u8>, b: Lent<'a>) {
    kept_out!();
    b.iter_mut().for_each(|x| all.push(x));
}
fn captured(p: *mut u8, all: &mut Vec<&mut u8>) {
    do_capture(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_take_apart<'a>(k: &mut Kept<'a>, b: Lent<'a>) {
    kept_out!();
    let Kept { one } = k;
    *one = b;
}
fn taken_apart(p: *mut u8, k: &mut Kept) {
    do_take_apart(k, unsafe { from_raw_parts_mut(p, 4) });
}

// An owner of std holds a borrow where what it is made over does.
fn do_writer<'a>(w: &mut Option<BufWriter<Lent<'a>>>, b: Lent<'a>) {
    kept_out!();
    *w = Some(BufWriter::new(b));
}
fn in_writer(p: *mut u8, w: &mut Option<BufWriter<Lent>>) {
    do_writer(w, unsafe { from_raw_parts_mut(p, 4) });
}

// What is written over has an end of its own, which runs first.
struct Ended<'a> {
    held: Lent<'a>,
}
impl Drop for Ended<'_> {
    fn drop(&mut self) {
        println!("end of {}", self.held.len());
    }
}
fn do_ended<'a>(e: &mut Ended<'a>, b: Lent<'a>) {
    kept_out!();
    *e = Ended { held: b };
}
fn in_ended(p: *mut u8, e: &mut Ended) {
    do_ended(e, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_cursor<'a>(all: &mut Vec<Cursor<Lent<'a>>>, b: Lent<'a>) {
    kept_out!();
    all.push(Cursor::new(b));
}
fn in_cursor(p: *mut u8, all: &mut Vec<Cursor<Lent>>) {
    do_cursor(all, unsafe { from_raw_parts_mut(p, 4) });
}

fn do_once<'a>(c: &OnceCell<Lent<'a>>, b: Lent<'a>) -> bool {
    kept_out!();
    c.set(b).is_ok()
}
fn in_once(p: *mut u8, c: &OnceCell<Lent>) -> bool {
    do_once(c, unsafe { from_raw_parts_mut(p, 4) })
}

// Nor is the call the end of it where a thread has the slice.
fn do_spawn(b: &'static mut [u8]) -> bool {
    kept_out!();
    std::thread::spawn(move || b[0] = 9).join().is_ok()
}
fn spawned(p: *mut u8) -> bool {
    do_spawn(unsafe { from_raw_parts_mut(p, 4) })
}

// By name. A closure is asked for by what the slice is of, so each has items of its own.
fn push_named<'a>(
    p: *mut u16,
    all: &mut Vec<&'a mut [u16]>,
    f: impl Fn(&mut Vec<&'a mut [u16]>, &'a mut [u16]),
) {
    f(all, unsafe { from_raw_parts_mut(p, 2) });
}
fn replace_named<'a>(
    p: *mut i16,
    k: &mut &'a mut [i16],
    f: fn(&mut &'a mut [i16], &'a mut [i16]) -> &'a mut [i16],
) {
    f(k, unsafe { from_raw_parts_mut(p, 2) });
}
fn set_named<'a>(
    p: *mut u32,
    c: &Cell<&'a mut [u32]>,
    f: impl Fn(&Cell<&'a mut [u32]>, &'a mut [u32]),
) {
    f(c, unsafe { from_raw_parts_mut(p, 1) });
}
fn insert_named<'a, F>(p: *mut i32, o: &mut Option<&'a mut [i32]>, f: F)
where
    F: Fn(&mut Option<&'a mut [i32]>, &'a mut [i32]) -> Option<&'a mut [i32]>,
{
    f(o, unsafe { from_raw_parts_mut(p, 1) });
}
fn send_named<'a, R>(
    p: *mut u64,
    tx: &Sender<&'a mut [u64]>,
    f: impl Fn(&Sender<&'a mut [u64]>, &'a mut [u64]) -> R,
) {
    f(tx, unsafe { from_raw_parts_mut(p, 1) });
}
fn write_named<'a>(
    p: *mut i64,
    to: *mut &'a mut [i64],
    f: unsafe fn(*mut &'a mut [i64], &'a mut [i64]),
) {
    unsafe { f(to, from_raw_parts_mut(p, 1)) };
}
fn from_named<'a>(
    p: *mut f32,
    all: &mut Vec<NonNull<[f32]>>,
    f: impl Fn(&'a mut [f32]) -> NonNull<[f32]>,
) {
    all.push(f(unsafe { from_raw_parts_mut(p, 1) }));
}

fn main() {
    kept_out!();
    let mut memory = [0u64; 4];
    let p = memory.as_mut_ptr().cast::<u8>();
    let (mut a, mut b, mut c) = ([1u8], [2u8], [3u8]);
    let mut all = Vec::new();
    push(p, &mut all);
    let mut k = Kept { one: &mut a };
    put(p, &mut k);
    println!("{}", replaced(p, &mut k));
    swapped(p, &mut k);
    in_cell(p, &Cell::new(Some(&mut b)));
    println!("{}", in_ref_cell(p, &RefCell::new(Vec::new())));
    let mut o = Some(&mut c[..]);
    written(p, &mut o);
    inserted(p, &mut o);
    println!("{}", in_option(p, &mut o));
    let (tx, rx) = channel();
    println!("{} {}", sent(p, &tx), rx.recv().unwrap().len());
    address(p, &Cell::new(p));
    let mut found = Vec::new();
    non_null(p, &mut found);
    let mut read = Vec::new();
    read_later(p, &mut read);
    println!("{} {}", found.len(), read[0][0]);
    let mut slot = None;
    item_put(p, &mut slot);
    let mut items = Vec::new();
    items_listed(p, &mut items);
    captured(p, &mut items);
    walk_kept(
        p,
        &mut Walk {
            rest: [].iter_mut(),
        },
    );
    taken_apart(p, &mut k);
    println!("{} {} {}", slot.is_some(), items.len(), spawned(p));
    let mut w = None;
    in_writer(p, &mut w);
    in_ended(p, &mut Ended { held: &mut [] });
    let mut cursors = Vec::new();
    in_cursor(p, &mut cursors);
    println!(
        "{} {} {}",
        w.is_some(),
        cursors.len(),
        in_once(p, &OnceCell::new())
    );
    push_named(p.cast(), &mut Vec::new(), Vec::push);
    replace_named(p.cast(), &mut &mut [1i16][..], std::mem::replace);
    set_named(p.cast(), &Cell::new(&mut [1u32][..]), Cell::set);
    insert_named(p.cast(), &mut None, Option::replace);
    let (tx, _rx) = channel();
    send_named(p.cast(), &tx, Sender::send);
    write_named(p.cast(), &mut &mut [1i64][..], std::ptr::write);
    from_named(p.cast(), &mut Vec::new(), NonNull::from);
}
