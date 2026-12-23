//! Shared cells held by structs, lists, maps and enum payloads, counted through derived clones.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

static mut TRACE: u64 = 0;
fn mark(v: u64) {
    unsafe { TRACE = TRACE * 100 + v }
}

struct Noisy(u64);
impl Drop for Noisy {
    fn drop(&mut self) {
        mark(self.0);
    }
}

#[derive(Clone)]
struct Account {
    name: String,
    ledger: Rc<RefCell<Vec<u32>>>,
}

struct Bank {
    accounts: Vec<Account>,
    by_name: HashMap<String, Rc<RefCell<Vec<u32>>>>,
    hits: Arc<Mutex<u64>>,
}

enum Slot {
    Full(Rc<RefCell<Noisy>>),
    Empty,
}

impl Bank {
    fn open(&mut self, name: &str) -> Account {
        let ledger = Rc::new(RefCell::new(Vec::new()));
        self.by_name.insert(name.to_string(), Rc::clone(&ledger));
        let account = Account { name: name.to_string(), ledger };
        self.accounts.push(account.clone());
        account
    }

    fn deposit(&self, name: &str, amount: u32) {
        if let Some(l) = self.by_name.get(name) {
            l.borrow_mut().push(amount);
        }
        *self.hits.lock().unwrap() += 1;
    }
}

fn slots() {
    let shared = Rc::new(RefCell::new(Noisy(7)));
    let list = vec![Slot::Full(shared.clone()), Slot::Empty, Slot::Full(shared.clone())];
    mark(Rc::strong_count(&shared) as u64);
    let copy = list.len();
    drop(list);
    mark(Rc::strong_count(&shared) as u64);
    mark(copy as u64);
}

pub fn run() -> String {
    slots();
    let mut bank = Bank { accounts: Vec::new(), by_name: HashMap::new(), hits: Arc::new(Mutex::new(0)) };
    let ann = bank.open("ann");
    let bob = bank.open("bob");
    bank.deposit("ann", 5);
    bank.deposit("ann", 6);
    bank.deposit("bob", 1);
    ann.ledger.borrow_mut().push(100);
    let totals: Vec<u32> = bank.accounts.iter().map(|a| a.ledger.borrow().iter().sum()).collect();
    for a in &bank.accounts {
        a.ledger.borrow_mut().push(2);
    }
    let count = Rc::strong_count(&ann.ledger);
    let hits = *bank.hits.lock().unwrap();
    let trace = unsafe { TRACE };
    format!("{} {} {totals:?} {} {count} {hits} {trace}", ann.name, bob.ledger.borrow().len(), ann.ledger.borrow().len())
}
