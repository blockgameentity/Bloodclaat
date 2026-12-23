//! A zeroed struct with an array of length zero, and a shared slab of a type with a long name.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[repr(C)]
pub struct Info {
    pub uptime: u64,
    pub loads: [u64; 3],
    pub tail: [u8; 0],
}

pub struct TheFirstOfTwoRatherLongStructureNamesToSpell(pub u32);
pub struct TheSecondOfTwoRatherLongStructureNamesToSpell(pub u32);

pub fn run() -> String {
    let info: Info = unsafe { std::mem::zeroed() };
    let shared: Rc<RefCell<HashMap<u32, Vec<(TheFirstOfTwoRatherLongStructureNamesToSpell, TheSecondOfTwoRatherLongStructureNamesToSpell)>>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let other = Rc::clone(&shared);
    other.borrow_mut().insert(1, vec![(TheFirstOfTwoRatherLongStructureNamesToSpell(2), TheSecondOfTwoRatherLongStructureNamesToSpell(3))]);
    let n = shared.borrow().len();
    format!("{} {} {} {}", info.uptime, info.loads[2], info.tail.len(), n)
}
