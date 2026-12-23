//! A type whose own method has the name the drop function would take.
use std::cell::RefCell;
use std::rc::Rc;

pub struct Guard {
    pub log: Rc<RefCell<Vec<u32>>>,
    pub id: u32,
}
impl Drop for Guard {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.id);
    }
}
impl Guard {
    pub fn dispose(&self) -> u32 {
        self.id * 10
    }
}

pub fn run() -> String {
    let log = Rc::new(RefCell::new(Vec::new()));
    let n;
    {
        let g = Guard { log: log.clone(), id: 4 };
        n = g.dispose();
    }
    let seen = log.borrow().len();
    format!("{} {}", n, seen)
}
