//! A write through a list's address must not reach a copy made of the list before or after.
#[inline(never)]
fn total(v: &[u32]) -> u32 {
    v.iter().sum()
}

struct Holder {
    list: Vec<u32>,
}

pub fn run() -> String {
    let mut list: Vec<u32> = vec![1, 2, 3, 4];
    let before = list.clone();
    let p = list.as_mut_ptr();
    let after = list.clone();
    let held = Holder { list: list.clone() };
    unsafe { *p.add(1) = 20 };
    let late = list.clone();
    unsafe { *p.add(2) = 30 };
    let mut out = format!("{} {} {} {} {}\n", total(&list), total(&before), total(&after), total(&held.list), total(&late));
    for x in list.iter_mut() {
        *x += 1;
    }
    out += &format!("{:?} {:?} {:?} {:?} {:?} {}\n", list, before, after, held.list, late, unsafe { *p.add(2) });
    out
}
