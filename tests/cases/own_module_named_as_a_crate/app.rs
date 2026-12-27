use api::wire::bag::Bag;

fn main() {
    let mut mine = Bag::default();
    println!("{:?}", mine.first());
    mine.put("a");
    mine.put("b");
    println!("{mine:?} {:?}", mine.first());
    let mut theirs = wire::Bag::default();
    theirs.put("c");
    println!("{:?}", Bag::from(theirs));
}
