use std::cell::RefCell;
use std::rc::Rc;

struct Io {
    registered: bool,
    fd: i32,
}

trait Loop {
    fn register(&self, io: &RefCell<Io>) -> i32;
    fn kill(&self, io: &RefCell<Io>);
}

struct Poll {
    base: i32,
}
impl Loop for Poll {
    fn register(&self, io: &RefCell<Io>) -> i32 {
        io.borrow_mut().registered = true;
        self.base + io.borrow().fd
    }
    fn kill(&self, io: &RefCell<Io>) {
        let (fd, registered) = {
            let held = io.borrow();
            (held.fd, held.registered)
        };
        println!("kill {fd} {registered}");
        if registered {
            io.borrow_mut().registered = false;
        }
    }
}

struct Async {
    dispatcher: Rc<RefCell<Io>>,
    inner: Rc<dyn Loop>,
}
impl Drop for Async {
    fn drop(&mut self) {
        self.inner.kill(&self.dispatcher);
        println!("after {}", self.dispatcher.borrow().registered);
    }
}

struct Own {
    io: RefCell<Io>,
}

fn flag(io: &RefCell<Io>) -> bool {
    io.borrow().registered
}

fn main() {
    let shared = Rc::new(RefCell::new(Io { registered: false, fd: 4 }));
    let poll: Rc<dyn Loop> = Rc::new(Poll { base: 10 });
    println!("{}", poll.register(&shared));
    println!("seen {}", shared.borrow().registered);
    let waiting = Async { dispatcher: shared.clone(), inner: poll.clone() };
    drop(waiting);
    println!("holder {}", flag(&shared));
    let own = Own { io: RefCell::new(Io { registered: false, fd: 7 }) };
    println!("{}", poll.register(&own.io));
    println!("field {} {}", flag(&own.io), own.io.borrow().registered);
}
