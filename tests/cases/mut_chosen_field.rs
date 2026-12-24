// A field chosen by a `match` on an enum of which one arm leaves, held while it is written.
#[derive(Debug)]
struct F { attrs: Vec<u32> }
#[derive(Debug)]
struct S { attrs: Vec<u32>, n: u32 }

#[derive(Debug)]
enum Item { Fn(F), Static(S), Other(u32) }

fn parse(mut item: Item, mut attrs: Vec<u32>) -> Result<Item, String> {
    let item_attrs = match &mut item {
        Item::Fn(item) => &mut item.attrs,
        Item::Static(item) => &mut item.attrs,
        Item::Other(_) => return Ok(item),
    };
    attrs.append(item_attrs);
    *item_attrs = attrs;
    Ok(item)
}

fn count(item: &mut Item) -> u32 {
    let mut total = 0;
    for extra in 0..3 {
        let kept = match item {
            Item::Fn(f) => &mut f.attrs,
            Item::Static(s) => &mut s.attrs,
            Item::Other(_) => break,
        };
        kept.push(extra);
        total += kept.len() as u32;
    }
    total
}

fn main() {
    println!("{:?}", parse(Item::Fn(F { attrs: vec![2] }), vec![1]));
    println!("{:?}", parse(Item::Static(S { attrs: vec![4], n: 1 }), vec![3]));
    println!("{:?}", parse(Item::Other(7), vec![3]));
    let mut s = Item::Static(S { attrs: vec![], n: 2 });
    println!("{} {s:?}", count(&mut s));
    let mut o = Item::Other(1);
    println!("{} {o:?}", count(&mut o));
}
