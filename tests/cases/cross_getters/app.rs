use base::Bag;

pub fn run() -> String {
    let mut bag = Bag { items: vec![1, 2, 3] };
    *bag.slot(1) += 5;
    *bag.slot(0) = 7;
    format!("{:?}", bag.items)
}
