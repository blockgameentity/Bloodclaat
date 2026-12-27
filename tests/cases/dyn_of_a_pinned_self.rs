// A trait seen as `dyn` whose supertrait takes `Pin<&mut Self>`, as hyper's `Io: Read + Write`.
use std::pin::Pin;

trait Read {
    fn poll_read(self: Pin<&mut Self>, up_to: u64) -> u64;
}

trait Io: Read {
    fn id(&self) -> u64;
}

struct Conn {
    left: u64,
}

impl Read for Conn {
    fn poll_read(mut self: Pin<&mut Self>, up_to: u64) -> u64 {
        let n = self.left.min(up_to);
        self.left -= n;
        n
    }
}

impl Io for Conn {
    fn id(&self) -> u64 {
        7
    }
}

struct Upgraded {
    io: Box<dyn Io + Unpin>,
}

fn main() {
    let mut up = Upgraded { io: Box::new(Conn { left: 5 }) };
    println!("{}", up.io.id());
    println!("{}", Pin::new(&mut *up.io).poll_read(3));
    println!("{}", Pin::new(&mut *up.io).poll_read(3));
}
