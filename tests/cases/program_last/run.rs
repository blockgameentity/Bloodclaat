// A program that is the last crate of the list: the package runs it, and ends as it does.
fn main() {
    ledger::enter(3);
    ledger::enter(4);
    println!("{}", totals::total());
    let limit = totals::total();
    assert!(limit < 5, "over the limit: {limit}");
    println!("not reached");
}
