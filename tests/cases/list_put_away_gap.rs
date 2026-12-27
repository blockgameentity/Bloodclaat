//@ gap: read_as_it_ends: address of a list's elements
//@ gap: read_on_the_way_out: address of a list's elements
// A list put away whose address is still read where Blood may have ended the list.
fn read_as_it_ends(n: u32) -> u32 {
    let mut lists: Vec<Vec<u32>> = Vec::new();
    let one = vec![n; 3];
    let p = one.as_ptr();
    lists.push(one);
    let mut sum = 0;
    for l in lists {
        sum += l.len() as u32;
        sum += unsafe { *p };
    }
    sum
}
struct Kept {
    p: *const u32,
    lists: Vec<Vec<u32>>,
}
fn read_on_the_way_out(n: u32) -> Result<*mut Kept, u32> {
    let mut lists: Vec<Vec<u32>> = Vec::new();
    let one = vec![n; 3];
    let p = one.as_ptr();
    lists.push(one);
    if n > 5 {
        return Err(unsafe { *p });
    }
    Ok(Box::into_raw(Box::new(Kept { p, lists })))
}
fn main() {
    println!("asked");
    if std::env::args().count() > 5 {
        println!(
            "{} {:?}",
            read_as_it_ends(3),
            read_on_the_way_out(6).is_ok()
        );
    }
}
