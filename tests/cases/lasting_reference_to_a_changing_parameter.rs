//! The same enum over what changes through `&`: every holder of the `&'static` sees one counter.
use std::sync::Mutex;

enum Owner<A: 'static> {
    Own(Box<A>),
    Static(&'static A),
}

static COUNT: Mutex<u32> = Mutex::new(0);

fn bump(o: &Owner<Mutex<u32>>) -> u32 {
    let m = match o {
        Owner::Own(m) => &**m,
        Owner::Static(m) => m,
    };
    *m.lock().unwrap() += 1;
    *m.lock().unwrap()
}

fn main() {
    println!("{} {}", bump(&Owner::Static(&COUNT)), bump(&Owner::Static(&COUNT)));
    println!("{}", bump(&Owner::Own(Box::new(Mutex::new(5)))));
}
