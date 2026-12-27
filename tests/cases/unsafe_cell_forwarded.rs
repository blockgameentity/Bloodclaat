// An `UnsafeCell` of a number lent through a trait's method and an implementation that forwards to the one of
// its parameter: what is written through `get` is seen by every holder of the cell, and by its owner after.
use std::cell::UnsafeCell;

trait Sink<Item> {
    type Error;
    fn count_in(&mut self, item: Item, at: &UnsafeCell<u32>) -> Result<(), Self::Error>;
}

struct Kept(Vec<u32>);

impl Sink<u32> for Kept {
    type Error = String;
    fn count_in(&mut self, item: u32, at: &UnsafeCell<u32>) -> Result<(), String> {
        if item == 0 {
            return Err(format!("nothing to add to {}", unsafe { *at.get() }));
        }
        self.0.push(item);
        unsafe { *at.get() += item };
        Ok(())
    }
}

struct Copied(Vec<u8>);

impl<'a> Sink<&'a [u8]> for Copied {
    type Error = u8;
    fn count_in(&mut self, item: &'a [u8], at: &UnsafeCell<u32>) -> Result<(), u8> {
        self.0.extend_from_slice(item);
        unsafe { *at.get() += item.len() as u32 };
        if item.len() > 2 { Err(item[0]) } else { Ok(()) }
    }
}

struct Fuse<S> {
    inner: S,
    done: bool,
}

impl<S: Sink<Item>, Item> Sink<Item> for Fuse<S> {
    type Error = S::Error;
    fn count_in(&mut self, item: Item, at: &UnsafeCell<u32>) -> Result<(), Self::Error> {
        self.done = true;
        self.inner.count_in(item, at)
    }
}

struct Holder {
    total: UnsafeCell<u32>,
    other: UnsafeCell<u32>,
}

fn main() {
    let at = UnsafeCell::new(5);
    let mut fuse = Fuse { inner: Kept(vec![1]), done: false };
    println!("{:?} {}", fuse.count_in(2, &at), unsafe { *at.get() });
    println!("{:?} {}", fuse.count_in(0, &at), unsafe { *at.get() });
    println!("{:?} {}", fuse.inner.count_in(30, &at), fuse.done);
    let mut lent = Fuse { inner: Copied(vec![]), done: false };
    println!("{:?}", lent.count_in(&[7, 8], &at));
    println!("{:?}", lent.count_in(&[9, 8, 7], &at));
    println!("{:?} {:?} {}", fuse.inner.0, lent.inner.0, at.into_inner());

    let holder = Holder { total: UnsafeCell::new(1), other: UnsafeCell::new(100) };
    let shared = &holder;
    println!("{:?} {:?}", fuse.count_in(4, &shared.total), fuse.count_in(6, &shared.other));
    println!("{} {}", unsafe { *holder.total.get() }, unsafe { *shared.other.get() });
}
