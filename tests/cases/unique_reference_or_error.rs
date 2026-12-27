//! `let x = place.as_mut().ok_or(e)?`, in a function that answers a `Result` and in one that answers a `Poll` of one; and a
//! shared part named by `as_mut` while the rest of `self` is changed.
use std::sync::{Arc, Mutex};
use std::task::Poll;

#[derive(Debug, PartialEq)]
enum Why {
    Closed,
    Empty,
}

#[derive(Debug)]
struct Refused {
    why: Why,
}

struct Line {
    left: u32,
}

struct Sender {
    line: Option<Line>,
    shared: Option<Arc<Mutex<Vec<u32>>>>,
    seen: u32,
}

impl Sender {
    fn take(&mut self) -> Result<u32, Refused> {
        let line = self.line.as_mut().ok_or(Refused { why: Why::Closed })?;
        if line.left == 0 {
            return Err(Refused { why: Why::Empty });
        }
        line.left -= 1;
        Ok(line.left)
    }

    fn poll(&mut self) -> Poll<Result<u32, Refused>> {
        let line = self.line.as_mut().ok_or(Refused { why: Why::Closed })?;
        line.left += 10;
        Poll::Ready(Ok(line.left))
    }

    fn note(&mut self) {
        self.seen += 1;
    }

    fn next(&mut self) -> Option<u32> {
        let shared = match self.shared.as_mut() {
            None => return None,
            Some(shared) => shared,
        };
        let got = shared.lock().unwrap().pop();
        match got {
            Some(n) => {
                self.note();
                Some(n)
            }
            None => {
                println!("{} there", shared.lock().unwrap().len());
                self.shared = None;
                None
            }
        }
    }
}

fn main() {
    let list = Arc::new(Mutex::new(vec![1, 2]));
    let mut tx = Sender { line: Some(Line { left: 1 }), shared: Some(list.clone()), seen: 0 };
    println!("{:?} {:?}", tx.take(), tx.take());
    println!("{}", matches!(tx.poll(), Poll::Ready(Ok(10))));
    println!("{:?}", tx.take());
    tx.line = None;
    println!("{:?} {}", tx.take(), matches!(tx.poll(), Poll::Ready(Err(Refused { why: Why::Closed }))));
    println!("{:?} {:?} {}", tx.next(), tx.next(), tx.seen);
    println!("{} {:?} {:?} {}", Arc::strong_count(&list), tx.next(), tx.next(), Arc::strong_count(&list));
}
