// `RefCell::try_borrow`: a loan to read where nothing changes the value, beside other readers, and an `Err` where
// `borrow` would panic.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct Log { lines: Rc<RefCell<Vec<u32>>> }
impl Log {
    fn count(&self) -> Option<usize> {
        match self.lines.try_borrow() {
            Ok(lines) => Some(lines.len()),
            Err(_) => None,
        }
    }
    fn first(&self) -> Option<u32> { self.lines.try_borrow().ok()?.first().copied() }
}

struct State { pass: Cell<u32>, kept: RefCell<Option<String>> }
thread_local! {
    static STATE: State = const { State { pass: Cell::new(0), kept: RefCell::new(None) } };
}
fn take() -> Option<String> {
    STATE
        .try_with(|state| {
            if state.pass.get() == 0 { assert!(state.kept.try_borrow().ok()?.is_none()); }
            state.pass.set(state.pass.get() + 1);
            state.kept.try_borrow_mut().ok()?.take()
        })
        .ok()?
}

fn main() {
    let log = Log { lines: Rc::new(RefCell::new(vec![4, 5])) };
    let reading = log.lines.borrow();
    println!("{:?} {:?} {}", log.count(), log.first(), log.lines.try_borrow_mut().is_err());
    drop(reading);
    let mut changing = log.lines.borrow_mut();
    changing.push(6);
    println!("{} {}", log.count().is_none(), log.first().is_none());
    drop(changing);
    println!("{:?} {}", log.count(), log.lines.try_borrow_mut().is_ok());
    if let Ok(lines) = log.lines.try_borrow() { println!("{:?} {}", *lines, log.lines.try_borrow().is_ok()); }
    println!("{:?}", take());
    STATE.with(|s| *s.kept.borrow_mut() = Some("kept".to_string()));
    STATE.with(|s| {
        let held = s.kept.borrow_mut();
        println!("{:?} {}", take(), held.is_some());
    });
    println!("{:?} {:?}", take(), take());
}
