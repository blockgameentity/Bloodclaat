// A boxed closure that takes a number out of a value that is dropped: the value itself stays where it is, and ends there.
//@ gap: stored closure over a part of a stored_closure_over_a_part_gap::Loud
pub struct Loud { left: u32 }
impl Drop for Loud { fn drop(&mut self) { println!("end {}", self.left); } }
pub struct Kept { call: Box<dyn FnOnce() -> u32> }

pub fn whole() -> u32 {
    let one = Loud { left: 1 };
    let kept = Kept { call: Box::new(move || { let all = one; all.left }) };
    (kept.call)()
}

pub fn part() -> u32 {
    let two = Loud { left: 2 };
    let kept = Kept { call: Box::new(move || two.left) };
    println!("made");
    (kept.call)()
}

pub fn run() -> String { format!("{} {}", whole(), part()) }
