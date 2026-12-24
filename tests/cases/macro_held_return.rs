//@ gap: a `&mut` held in a struct while its owner is used
// A macro-written `return` beside the last use of a `&mut` of the macro's own that a struct holds.
// Which of them comes first, the places the macro leaves do not say.
struct Holder<'a> { at: &'a mut Vec<u32> }

macro_rules! leave_or_add {
    () => {{
        let mut list: Vec<u32> = Vec::new();
        list.push(1);
        let held = Holder { at: &mut list };
        if held.at.len() > 9 {
            return 9;
        }
        held.at.push(2);
        list.len() as u32
    }};
}

macro_rules! add {
    () => {{
        let mut list: Vec<u32> = Vec::new();
        list.push(1);
        let held = Holder { at: &mut list };
        held.at.push(2);
        list.len() as u32
    }};
}

// The same without the `return`, where the order is all that counts.
fn added(extra: u32) -> u32 {
    let n = add!();
    n + extra
}

fn counted(extra: u32) -> u32 {
    let n = leave_or_add!();
    n + extra
}

pub fn run() -> String {
    format!("{} {}", added(1), counted(1))
}
