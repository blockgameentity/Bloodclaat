use std::cell::RefCell;
use std::rc::Rc;

struct Context {
    callbacks: Vec<Box<dyn FnMut(u32)>>,
}

fn keep<T: ?Sized>(all: &mut Vec<Box<T>>, callback: Box<T>) {
    all.push(callback);
}

impl Context {
    fn on<F>(&mut self, callback: F)
    where
        F: FnMut(u32) + 'static,
    {
        keep::<dyn FnMut(u32)>(&mut self.callbacks, Box::new(callback));
    }

    fn then<F: FnMut(u32) + 'static>(&mut self, name: &str, callback: F) -> usize {
        self.callbacks.push(Box::new(callback));
        name.len()
    }

    fn fire(&mut self, n: u32) {
        for c in self.callbacks.iter_mut() {
            c(n);
        }
    }
}

fn note(n: u32) {
    println!("note {n}");
}

fn main() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut context = Context { callbacks: Vec::new() };
    let kept = seen.clone();
    context.on(move |n| kept.borrow_mut().push(n));
    let factor = 10;
    let kept = seen.clone();
    let len = context.then("abc", move |n| kept.borrow_mut().push(n * factor));
    context.on(note);
    context.fire(1);
    context.fire(2);
    println!("{:?} {len}", seen.borrow());
}
