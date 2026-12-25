// A boxed closure that owns a value with drop work is ended by `drop(Box::from_raw(p))` and not by
// a call through `p`.
struct Said(u32);

impl Drop for Said {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

type Handler = Box<dyn Fn(u32) -> u32>;

fn number(s: &Said) -> u32 {
    s.0
}

fn connect(f: Handler) -> *mut Handler {
    Box::into_raw(Box::new(f))
}

fn main() {
    let said = Said(1);
    let p = connect(Box::new(move |a| a + number(&said)));
    let q = connect(Box::new(|a| a * 2));
    let f: &Handler = unsafe { &*p };
    println!("{} {}", f(3), unsafe { (&*q)(5) });
    unsafe { drop(Box::from_raw(p)) };
    println!("after");
    unsafe { drop(Box::from_raw(q)) };
}
