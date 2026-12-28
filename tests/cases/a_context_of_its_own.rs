// Types of the program named as those that polling by hand needs: `Context`, `Poll` and a trait `Future`.
use std::pin::Pin;

#[derive(Debug)]
struct Context { user: String, tries: u32 }
#[derive(Debug, PartialEq)]
enum Poll { Open, Closed(u32) }
trait Future { fn year(&self) -> u32; }
impl Future for Context { fn year(&self) -> u32 { 2030 + self.tries } }

struct Later { left: u32 }
impl std::future::Future for Later {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<u32> {
        if self.left == 0 { return std::task::Poll::Ready(7); }
        self.left -= 1;
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    }
}

fn main() {
    let context = Context { user: "ann".to_string(), tries: 2 };
    let poll = if context.tries > 1 { Poll::Closed(context.year()) } else { Poll::Open };
    println!("{context:?} {} {poll:?} {}", context.user, poll == Poll::Open);
    let mut later = Later { left: 2 };
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    for _ in 0..3 { println!("{:?}", std::future::Future::poll(Pin::new(&mut later), &mut cx)); }
}
