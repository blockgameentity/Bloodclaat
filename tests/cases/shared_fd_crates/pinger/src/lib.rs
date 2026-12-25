use rustix::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::sync::Arc;

fn say(what: &str, fd: BorrowedFd<'_>) {
    println!("{} {}", what, fd.as_raw_fd() > 2);
}

#[derive(Debug)]
struct FlagOnDrop(Arc<OwnedFd>);
impl Drop for FlagOnDrop {
    fn drop(&mut self) {
        say("close", self.0.as_fd());
    }
}

#[derive(Debug, Clone)]
pub struct Ping {
    event: Arc<FlagOnDrop>,
}
impl Ping {
    pub fn ping(&self) {
        say("ping", self.event.0.as_fd());
    }
}

#[derive(Debug)]
struct ArcAsFd(Arc<OwnedFd>);

#[derive(Debug)]
pub struct Source {
    event: ArcAsFd,
}
impl Source {
    pub fn read(&self) {
        say("read", (self.event.0).as_fd());
    }
}

pub fn make(read: OwnedFd) -> (Ping, Source) {
    let fd = Arc::new(read);
    let ping = Ping { event: Arc::new(FlagOnDrop(Arc::clone(&fd))) };
    let source = Source { event: ArcAsFd(fd) };
    (ping, source)
}
