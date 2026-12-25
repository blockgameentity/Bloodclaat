// The writes go to the owner's list: a list of copies would take them.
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
