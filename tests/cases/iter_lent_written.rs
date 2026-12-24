//@ gap: a list of what an iterator lends to be written
// A list of copies would take the writes, and the owner would keep the old values.
fn bump<'a>(xs: impl IntoIterator<Item = &'a mut u32>) {
    for x in xs {
        *x += 1;
    }
}

fn main() {
    let mut nums = vec![1, 2];
    bump(nums.iter_mut());
    println!("{nums:?}");
}
