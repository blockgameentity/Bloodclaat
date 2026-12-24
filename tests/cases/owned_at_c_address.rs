//! A struct at its C address held by value: a local, an argument, an answer and a box own its
//! memory, a move hands the address on, and `Drop` runs once, where Rust runs it.

#[repr(C)]
struct Counted {
    weight: u32,
    hits: u32,
    ended: *mut u32,
}

impl Drop for Counted {
    fn drop(&mut self) {
        println!("drop of weight {} hit {}", self.weight, self.hits);
        // SAFETY: the counter outlives the object.
        unsafe { *self.ended += self.weight };
    }
}

unsafe extern "C" {
    fn calloc(n: usize, size: usize) -> *mut u32;
}

fn make(weight: u32, ended: *mut u32) -> Counted {
    Counted { weight, hits: 0, ended }
}

fn hit(c: &mut Counted) {
    c.hits += 1;
}

fn weigh(c: Counted) -> u32 {
    c.weight * 10 + c.hits
}

fn main() {
    // SAFETY: room for one count.
    let ended = unsafe { calloc(1, 4) };
    let mut a = make(1, ended);
    hit(&mut a);
    hit(&mut a);
    a.weight += 1;
    println!("{} {}", a.weight, a.hits);
    let b = a;
    println!("weighed {}", weigh(b));
    println!("after weigh {}", unsafe { *ended });

    let mut c = make(4, ended);
    hit(&mut c);
    c = make(8, ended);
    println!("after assign {} {}", unsafe { *ended }, c.hits);

    let raw = Box::into_raw(Box::new(c));
    hit(unsafe { &mut *raw });
    println!("raw {}", unsafe { (*raw).hits });
    let back = unsafe { Box::from_raw(raw) };
    println!("back {} {}", back.weight, back.hits);
    drop(back);
    println!("after drop {}", unsafe { *ended });

    let boxed = Box::new(make(16, ended));
    println!("boxed {}", boxed.weight);
    let made = Box::into_raw(Box::new(Counted { weight: 32, hits: 0, ended }));
    drop(unsafe { Box::from_raw(made) });
    println!("end {}", unsafe { *ended });

    let mut d = make(64, ended);
    let p = &mut d as *mut Counted;
    hit(unsafe { &mut *p });
    d = make(128, ended);
    println!("through {} {}", unsafe { (*p).weight }, unsafe { (*p).hits });
    let other = make(256, ended);
    d = other;
    hit(&mut d);
    println!("through {} {} is {}", unsafe { (*p).weight }, unsafe { (*p).hits }, d.weight);
    println!("ended {}", unsafe { *ended });
}
