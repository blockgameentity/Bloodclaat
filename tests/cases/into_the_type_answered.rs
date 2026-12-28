//! A function that makes its answer with `into()`, of whatever type its caller asks for: the `Result` itself, a `Poll` of
//! it or one of the program's own, as flume's `send` and `recv` answer. std has `From<T> for T` and `From<T> for Poll<T>`.
use std::task::Poll;

#[derive(Debug)]
enum Missing {
    Empty,
    Gone(String),
}

#[derive(Debug)]
struct Told {
    good: bool,
    text: String,
}

impl From<Result<String, Missing>> for Told {
    fn from(from: Result<String, Missing>) -> Self {
        match from {
            Ok(text) => Told { good: true, text },
            Err(Missing::Gone(text)) => Told { good: false, text },
            Err(Missing::Empty) => Told { good: false, text: "empty".into() },
        }
    }
}

struct Shelf {
    items: Vec<String>,
    closed: bool,
}

impl Shelf {
    fn take<R: From<Result<String, Missing>>>(&mut self, wait: bool, block: impl FnOnce(usize) -> R) -> R {
        if let Some(item) = self.items.pop() {
            Ok(item).into()
        } else if self.closed {
            Err(Missing::Gone(format!("closed after {}", self.items.len()))).into()
        } else if wait {
            block(self.items.len())
        } else {
            Err(Missing::Empty).into()
        }
    }
}

/// Takes the next item, or tells its task to wait.
fn poll_next(shelf: &mut Shelf) -> Poll<Result<String, Missing>> {
    shelf.take(true, |_| Poll::Pending)
}

fn counted<N, R>(n: N, twice: bool) -> R
where
    N: Copy + std::ops::Add<Output = N>,
    R: From<Option<N>>,
{
    if twice { Some(n + n).into() } else { None.into() }
}

fn main() {
    let mut shelf = Shelf { items: vec!["a".to_string(), "b".to_string(), "c".to_string()], closed: false };
    let plain: Result<String, Missing> = shelf.take(false, |_| unreachable!());
    println!("{plain:?}");
    let polled = poll_next(&mut shelf);
    println!("{polled:?}");
    println!("{:?}", shelf.take::<Told>(false, |_| unreachable!()));
    println!("{:?}", shelf.take(true, |n| Told { good: false, text: format!("waits at {n}") }));
    let polled: Poll<Result<String, Missing>> = shelf.take(true, |_| Poll::Pending);
    println!("{}", polled.is_pending());
    println!("{:?}", shelf.take::<Result<String, Missing>>(false, |_| unreachable!()));
    shelf.closed = true;
    println!("{:?}", shelf.take::<Poll<Result<String, Missing>>>(false, |_| Poll::Pending));

    let some: Option<u32> = counted(21, true);
    let none: Poll<Option<u8>> = counted(1, false);
    println!("{some:?} {none:?} {:?}", Poll::from(3.5f64));
}
