//! A generic function that only borrows or hands on a value leaves its drop to the caller.
struct Proxy {
    id: u32,
}

impl Drop for Proxy {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

trait Id {
    fn id(&self) -> u32;
}

impl Id for Proxy {
    fn id(&self) -> u32 {
        self.id
    }
}

fn send<I: Id>(p: &I, request: u32) -> u32 {
    p.id() + request
}

fn twice<I: Id>(p: &I) -> u32 {
    send(p, 1) + send(p, 2)
}

fn pass<I: Id>(p: I) -> I {
    println!("pass {}", p.id());
    p
}

impl Proxy {
    fn destroy(&self) -> u32 {
        twice(self)
    }
}

pub fn run() -> String {
    let a = Proxy { id: 1 };
    let x = a.destroy();
    let b = pass(Proxy { id: 2 });
    let y = send(&b, 10) + twice(&a);
    println!("end");
    format!("{x} {y}\n")
}
