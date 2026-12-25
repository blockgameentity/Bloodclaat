use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::sync::Arc;

struct Flag(Arc<OwnedFd>);
impl Drop for Flag {
    fn drop(&mut self) {
        println!("drop {}", self.0.as_raw_fd() > 2);
        show("drop as_fd", self.0.as_fd());
    }
}

#[derive(Clone)]
struct Ping {
    event: Arc<Flag>,
}
impl Ping {
    fn ping(&self) {
        show("ping", self.event.0.as_fd());
    }
}

fn show(what: &str, fd: BorrowedFd<'_>) {
    println!("{what} {}", fd.as_raw_fd() > 2);
}

fn main() {
    let file = std::fs::File::open("/dev/null").unwrap();
    let fd = Arc::new(OwnedFd::from(file));
    show("arc", fd.as_fd());
    println!("raw {}", fd.as_raw_fd() > 2);
    let ping = Ping { event: Arc::new(Flag(Arc::clone(&fd))) };
    show("field", ping.event.0.as_fd());
    ping.clone().ping();
    show("deref", (*ping.event.0).as_fd());
}
