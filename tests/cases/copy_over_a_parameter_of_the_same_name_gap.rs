//! A method copied for `Wrap<B>`, asked from a function whose own parameter is called `B` too, as hyper's
//! `SendStream<SendBuf<B>>` calls h2's `SendStream<B>::send_data`.
//@ gap: shared handle on a value of a type parameter
use std::sync::{Arc, Mutex};

pub trait Buf {
    fn remaining(&self) -> usize;
}

impl Buf for String {
    fn remaining(&self) -> usize {
        self.len()
    }
}

pub enum SendBuf<B> {
    Buf(B),
    None,
}

impl<B: Buf> Buf for SendBuf<B> {
    fn remaining(&self) -> usize {
        match self {
            SendBuf::Buf(b) => b.remaining(),
            SendBuf::None => 0,
        }
    }
}

pub struct Queue<B> {
    held: Arc<Mutex<Vec<B>>>,
}

impl<B: Buf> Queue<B> {
    fn push(&mut self, b: B, end: bool) -> Result<usize, String> {
        if end && b.remaining() > 9 {
            return Err("too long".to_string());
        }
        let mut held = self.held.lock().unwrap();
        held.push(b);
        Ok(held.iter().map(|b| b.remaining()).sum())
    }
}

pub struct SendStream<B: Buf> {
    inner: Queue<B>,
}

impl<B: Buf> SendStream<B> {
    pub fn send_data(&mut self, data: B, end: bool) -> Result<usize, String> {
        self.inner.push(data, end).map_err(|e| format!("h2: {e}"))
    }
}

impl<B: Buf> Drop for SendStream<B> {
    fn drop(&mut self) {
        println!("ended with {}", self.inner.held.lock().unwrap().len());
    }
}

trait SendStreamExt {
    fn send_eos_frame(&mut self) -> Result<usize, String>;
}

impl<B: Buf> SendStreamExt for SendStream<SendBuf<B>> {
    fn send_eos_frame(&mut self) -> Result<usize, String> {
        self.send_data(SendBuf::None, true).map_err(|e| format!("body: {e}"))
    }
}

fn main() {
    let mut s = SendStream { inner: Queue { held: Arc::new(Mutex::new(vec![SendBuf::Buf("abc".to_string())])) } };
    println!("{:?}", s.send_eos_frame());
    println!("{:?}", s.send_data(SendBuf::Buf("0123456789".to_string()), true));
}
