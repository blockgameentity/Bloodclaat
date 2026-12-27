//! An implementation that forwards to the one of a parameter, with that one's error for its own, and a method that
//! has no translation: it stops where it is reached, under the signature the trait asks for.
//! An `UnsafeCell` of a text has no translation; one of a number has (`unsafe_cell_forwarded`).
//@ gap: type std::UnsafeCell
use std::cell::UnsafeCell;
use std::pin::Pin;

pub trait Sink<Item> {
    type Error;
    fn ready(&mut self) -> bool;
    fn start_send(self: Pin<&mut Self>, item: Item) -> Result<(), Self::Error>;
    fn count_in(&mut self, item: Item, at: &UnsafeCell<String>) -> Result<(), Self::Error>;
    fn send_all(&mut self, items: Vec<Item>) -> Result<usize, Self::Error>;
}

pub struct Kept(Vec<u32>);

impl Sink<u32> for Kept {
    type Error = String;
    fn ready(&mut self) -> bool {
        self.0.len() < 3
    }
    fn start_send(self: Pin<&mut Self>, item: u32) -> Result<(), String> {
        self.get_mut().0.push(item);
        Ok(())
    }
    fn count_in(&mut self, item: u32, at: &UnsafeCell<String>) -> Result<(), String> {
        unsafe { (*at.get()).push_str(&item.to_string()) };
        Ok(())
    }
    fn send_all(&mut self, items: Vec<u32>) -> Result<usize, String> {
        if items.is_empty() { return Err("nothing".to_string()) }
        let count = items.len();
        self.0.extend(items);
        Ok(count)
    }
}

/// Its items are lent.
pub struct Copied(Vec<u8>);

impl<'a> Sink<&'a [u8]> for Copied {
    type Error = u8;
    fn ready(&mut self) -> bool {
        self.0.is_empty()
    }
    fn start_send(self: Pin<&mut Self>, item: &'a [u8]) -> Result<(), u8> {
        self.get_mut().0.extend_from_slice(item);
        Ok(())
    }
    fn count_in(&mut self, item: &'a [u8], at: &UnsafeCell<String>) -> Result<(), u8> {
        unsafe { (*at.get()).push_str(&item.len().to_string()) };
        Ok(())
    }
    fn send_all(&mut self, items: Vec<&'a [u8]>) -> Result<usize, u8> {
        for item in &items { self.0.extend_from_slice(item) }
        Ok(self.0.len())
    }
}

pub struct Fuse<S> {
    inner: S,
    done: bool,
}

impl<S: Sink<Item>, Item> Sink<Item> for Fuse<S> {
    type Error = S::Error;
    fn ready(&mut self) -> bool {
        !self.done && self.inner.ready()
    }
    fn start_send(self: Pin<&mut Self>, item: Item) -> Result<(), Self::Error> {
        let this = unsafe { self.get_unchecked_mut() };
        unsafe { Pin::new_unchecked(&mut this.inner) }.start_send(item)
    }
    fn count_in(&mut self, item: Item, at: &UnsafeCell<String>) -> Result<(), Self::Error> {
        self.inner.count_in(item, at)
    }
    fn send_all(&mut self, items: Vec<Item>) -> Result<usize, Self::Error> {
        self.inner.send_all(items)
    }
}

pub fn run() -> String {
    let mut fuse = Fuse { inner: Kept(vec![1]), done: false };
    let sent = fuse.send_all(vec![2, 3]);
    format!("{} {sent:?}", fuse.ready())
}
