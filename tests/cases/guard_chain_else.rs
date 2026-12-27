// A guard taken by a `let` in a chain that has an `else`: it is let go before the `else` runs.
use std::cell::RefCell;
use std::sync::Mutex;

struct Table {
    names: Mutex<Vec<String>>,
    last: RefCell<Option<String>>,
}

impl Table {
    fn note(&self, on: bool, at: usize) -> String {
        if on && let Some(name) = self.names.lock().unwrap().get_mut(at) {
            name.push('!');
            name.clone()
        } else {
            // Would wait for ever if the lock were still held.
            self.names.lock().unwrap().push(format!("n{at}"));
            String::from("new")
        }
    }

    fn look(&self, long: usize) -> Option<usize> {
        for n in 0..4 {
            if n > 0 && let Some(last) = self.last.borrow().as_ref() && last.len() > long {
                if n == 2 {
                    return Some(last.len());
                }
                continue;
            } else if n == 3 {
                break;
            } else {
                *self.last.borrow_mut() = Some("x".repeat(n + 2));
            }
        }
        None
    }

    fn unit(&self, at: usize) {
        if at < 9 && let Some(name) = self.names.lock().unwrap().first_mut() {
            *name = format!("{name}{at}");
        } else {
            self.names.lock().unwrap().clear();
        }
    }
}

fn main() {
    let t = Table { names: Mutex::new(vec!["a".to_string()]), last: RefCell::new(None) };
    println!("{} {} {}", t.note(true, 0), t.note(false, 0), t.note(true, 7));
    println!("{:?} {:?}", t.look(1), t.look(9));
    t.unit(3);
    println!("{:?} {:?}", t.names.lock().unwrap(), t.last.borrow());
    t.unit(9);
    println!("{:?}", t.names.lock().unwrap());
}
