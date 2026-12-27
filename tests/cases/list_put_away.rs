// The address of a list's elements that is then put away: in one branch, with ways out before that, for a loop to end.
struct Kept {
    pointers: Vec<u64>,
    _lists: Vec<Vec<u32>>,
}
fn wrap(counts: &[usize]) -> Result<*mut Kept, i32> {
    let mut lists: Vec<Vec<u32>> = Vec::new();
    let mut pointers = Vec::new();
    for &n in counts {
        let mut one = Vec::new();
        for k in 0..n {
            one.push(k as u32 * 3);
        }
        let ptr = if one.is_empty() {
            0
        } else {
            one.as_ptr() as u64
        };
        lists.push(one);
        pointers.push(ptr);
    }
    let Some(last) = counts.last() else {
        return Err(-1);
    };
    if *last > 9 {
        return Err(-2);
    }
    Ok(Box::into_raw(Box::new(Kept {
        pointers,
        _lists: lists,
    })))
}
enum Keep {
    List(Vec<u8>),
    Not(u32),
}
fn fill(n: u8, into: &mut Vec<u8>) -> bool {
    into.extend(1..=n);
    n % 2 == 1
}
fn give(list: Vec<u8>, back: &mut usize) {
    *back += list.len();
}
fn check(n: u8) -> Option<u32> {
    if n > 6 { None } else { Some(n.into()) }
}
static FIXED: [u8; 8] = [7; 8];
fn sum(counts: &[u8], back: &mut usize) -> Option<u32> {
    let mut keep: Vec<Keep> = Vec::new();
    let mut all: Vec<&[u8]> = Vec::new();
    for &n in counts {
        let mut list = Vec::new();
        let start: *const u8 = if fill(n, &mut list) {
            let p = list.as_ptr();
            keep.push(Keep::List(list));
            p
        } else {
            give(list, back);
            keep.push(Keep::Not(check(n)?));
            FIXED.as_ptr()
        };
        all.push(unsafe { std::slice::from_raw_parts(start, n as usize) });
    }
    let sum = all
        .iter()
        .map(|s| s.iter().map(|&b| u32::from(b)).sum::<u32>())
        .sum();
    drop(all);
    for k in keep {
        match k {
            Keep::List(l) => give(l, back),
            Keep::Not(n) => *back += n as usize,
        }
    }
    Some(sum)
}
fn table(parts: &[u16]) -> (*mut u16, i32) {
    let mut table: Vec<u16> = parts.iter().map(|p| p + 1).collect();
    let pointer = table.as_mut_ptr();
    let len = table.len() as i32;
    std::mem::forget(table);
    (pointer, len)
}
fn main() {
    println!("{:?} {:?}", wrap(&[]).is_err(), wrap(&[1, 10]).map(|_| ()));
    let k = wrap(&[3, 0, 5]).unwrap();
    let k = unsafe { Box::from_raw(k) };
    for (p, n) in k.pointers.iter().zip([3usize, 0, 5]) {
        for i in 0..n {
            print!("{} ", unsafe { *(*p as *const u32).add(i) });
        }
    }
    println!();
    let mut back = 0;
    println!(
        "{:?} {:?} {back}",
        sum(&[3, 4, 5], &mut back),
        sum(&[3, 8], &mut 0)
    );
    let (p, n) = table(&[4, 5]);
    println!("{n} {} {}", unsafe { *p }, unsafe { *p.add(1) });
}
