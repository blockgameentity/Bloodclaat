// Arrays of structs that lie in a struct behind a raw pointer: each item keeps its address, is written
// there through any reference to it, and ends with what holds it.
#[repr(C)]
struct Item { id: u32, owner: *const Shelf, name: String, marks: Vec<u32>, data: Data }
#[repr(C)]
#[derive(Default)]
struct Data { kind: u16, id: [u8; 4], at: u64 }
#[repr(C)]
struct Plain { a: u8, b: u32 }
#[repr(C)]
struct Shelf { size: u32, items: [Item; 3], plain: [Plain; 2], last: u64 }

impl Drop for Item { fn drop(&mut self) { println!("end {} {} {:?}", self.id, self.name, self.marks); } }
impl Drop for Shelf { fn drop(&mut self) { println!("end shelf of {}", self.items.len()); } }

impl Item {
    fn new(n: usize) -> Item { Item { id: n as u32, owner: std::ptr::null(), name: format!("item {n}"), marks: vec![], data: Data { kind: n as u16 + 1, ..Default::default() } } }
    fn rename(&mut self, to: &str) { self.name = to.to_string(); self.id += 10; }
}
fn moved(d: &mut Data) { d.at += 1000; d.kind = 6; }
fn total(items: &[Item]) -> u32 { items.iter().map(|i| i.id).sum() }
fn mark(items: &mut [Item; 3], with: u32) { for i in items.iter_mut() { i.marks.push(with + i.id); } }
fn longest(items: &[Item; 3]) -> usize { let mut n = 0; for i in items { n = n.max(i.name.len()); } n }

fn main() {
    let shelf = Box::into_raw(Box::new(Shelf {
        size: 3, items: std::array::from_fn(Item::new), plain: [Plain { a: 1, b: 2 }, Plain { a: 3, b: 4 }], last: 99,
    }));
    unsafe {
        for item in &mut (*shelf).items { item.owner = shelf; }
        (*shelf).items[1].rename("the renamed one");
        (*shelf).items[2].id = 7;
        (*shelf).plain[1].b += 40;
        (*shelf).items[0].data.id[2] = 5;
        (*shelf).items[2].data = Data { kind: 9, id: [1, 2, 3, 4], at: 77 };
        moved(&mut (*shelf).items[1].data);
        mark(&mut (*shelf).items, 100);
        let s = &*shelf;
        println!("{} {} {}", total(&s.items), longest(&s.items), s.last);
        println!("{:?} {}", s.items[1].marks, s.plain[1].b + s.plain[0].a as u32);
        let first = &s.items[0] as *const Item;
        let third = &s.items[2] as *const Item;
        println!("{} {}", third as usize - first as usize == 2 * size_of::<Item>(), (*third).id);
        println!("{}", s.items.iter().all(|i| std::ptr::eq(i.owner, shelf)));
        println!("{:?}", s.items.iter().position(|i| std::ptr::eq(i, third)));
        for (n, i) in s.items.iter().enumerate() { println!("{n} {} {} {:?}", i.id, i.name, i.marks); }
        for i in &s.items { println!("{} {:?} {}", i.data.kind, i.data.id, i.data.at); }
        let found = s.items.iter().find(|i| i.id == 11).map(|i| i.name.clone());
        println!("{found:?} {}", (*(*third).owner).size);

        drop(Box::from_raw(shelf));
    }
}
