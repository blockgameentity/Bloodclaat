use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static BUF: RefCell<String> = const { RefCell::new(String::new()) };
}

struct Log {
    lines: Rc<RefCell<Vec<u32>>>,
}

impl Log {
    fn add(&self, n: u32) -> bool {
        match self.lines.try_borrow_mut() {
            Ok(mut lines) => {
                lines.push(n);
                true
            }
            Err(_) => false,
        }
    }
}

fn say(word: &str) {
    BUF.with(|buf| match buf.try_borrow_mut() {
        Ok(mut held) => {
            held.push_str(word);
            println!("{} {}", held.len(), buf.try_borrow_mut().is_err());
        }
        Err(_) => println!("busy"),
    });
}

fn main() {
    let log = Log { lines: Rc::new(RefCell::new(Vec::new())) };
    println!("{}", log.add(1));
    let held = log.lines.borrow();
    println!("{} {}", held.len(), log.add(2));
    drop(held);
    println!("{}", log.add(3));
    let seen = log.lines.borrow();
    println!("{:?}", *seen);
    drop(seen);
    say("ab");
    say("c");
}
