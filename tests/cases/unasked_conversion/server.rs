// A server's crate with a request made for tests, which nothing in the program names.
use std::collections::VecDeque;
use std::io::{Cursor, Read};
use std::sync::{Arc, Mutex};

pub struct Request {
    body: Box<dyn Read + Send + 'static>,
    path: String,
}

impl Request {
    pub fn text(mut self) -> String {
        let mut out = self.path;
        self.body.read_to_string(&mut out).unwrap();
        out
    }
}

pub struct Limited<R> {
    source: R,
    left: usize,
}

impl<R: Read> Read for Limited<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.left.min(buf.len());
        let got = self.source.read(&mut buf[..n])?;
        self.left -= got;
        Ok(got)
    }
}

pub fn new_request<R: Read + Send + 'static>(path: &str, source: R, left: usize) -> Request {
    Request { body: Box::new(Limited { source, left }), path: path.to_string() }
}

/// A request with a body that is lent for good.
pub struct TestRequest {
    body: &'static str,
    path: String,
}

impl TestRequest {
    pub fn new(body: &'static str) -> TestRequest {
        TestRequest { body, path: "/test".to_string() }
    }
}

impl From<TestRequest> for Request {
    fn from(mock: TestRequest) -> Request {
        new_request(&mock.path, mock.body.as_bytes(), mock.body.len())
    }
}

/// A request with a body of its own.
pub struct Plain {
    pub body: Vec<u8>,
}

impl From<Plain> for Request {
    fn from(p: Plain) -> Request {
        let n = p.body.len();
        new_request("/plain ", Cursor::new(p.body), n)
    }
}

pub struct Queue {
    waiting: Mutex<VecDeque<Request>>,
}

impl Queue {
    pub fn new() -> Arc<Queue> {
        Arc::new(Queue { waiting: Mutex::new(VecDeque::new()) })
    }
    pub fn push(&self, r: Request) {
        self.waiting.lock().unwrap().push_back(r);
    }
    pub fn pop(&self) -> Option<Request> {
        self.waiting.lock().unwrap().pop_front()
    }
}
