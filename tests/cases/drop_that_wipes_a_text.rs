// A holder whose `Drop` calls a trait that `String`, `str` and `Option` have each their own way: zeroize's
// Zeroizing<String> and Zeroizing<Option<String>>.
use std::cell::RefCell;

thread_local! { static SEEN: RefCell<Vec<String>> = RefCell::new(Vec::new()); }
fn note(what: String) { SEEN.with(|s| s.borrow_mut().push(what)); }

pub trait Wipe { fn wipe(&mut self); }
impl Wipe for str { fn wipe(&mut self) { note(format!("text of {}", self.len())); } }
impl Wipe for String { fn wipe(&mut self) { note(format!("string {self}")); self.clear(); } }
impl Wipe for u32 { fn wipe(&mut self) { note(format!("number {self}")); *self = 0; } }

pub struct Wiping<Z: Wipe>(Z);
impl<Z: Wipe> Wiping<Z> { pub fn new(value: Z) -> Self { Wiping(value) } }
impl<Z: Wipe> Drop for Wiping<Z> { fn drop(&mut self) { self.0.wipe() } }

struct Login { name: String, pass: Wiping<String>, pin: Wiping<u32> }

pub fn run() -> String {
    {
        let login = Login { name: "ann".to_string(), pass: Wiping::new("secret".to_string()), pin: Wiping::new(7) };
        note(format!("{} {} {}", login.name, login.pass.0.len(), login.pin.0));
    }
    drop(Wiping::new(String::from("last")));
    SEEN.with(|s| s.borrow().join(", "))
}
