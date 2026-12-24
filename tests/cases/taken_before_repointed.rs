//! What a name took through a reference stays what it was when the holder of the reference is pointed elsewhere.
struct Item {
    x: u64,
    list: [u64; 3],
}

struct Walk<'a> {
    cur: &'a Item,
    next: &'a Item,
}

impl<'a> Walk<'a> {
    fn step(&mut self) -> u64 {
        let a = self.cur;
        let first = &self.cur.list[0];
        self.cur = self.next;
        a.x * 100 + first * 10 + self.cur.x
    }

    fn hop(&mut self) {
        self.cur = self.next;
    }

    fn hopped(&mut self) -> u64 {
        let a = self.cur;
        self.hop();
        a.x * 10 + self.cur.x
    }

    fn matched(&mut self) -> u64 {
        match self.cur.list {
            [ref head, ..] => {
                self.cur = self.next;
                *head
            }
        }
    }
}

fn main() {
    let one = Item { x: 1, list: [2, 3, 4] };
    let two = Item { x: 5, list: [6, 7, 8] };
    let mut w = Walk { cur: &one, next: &two };
    println!("{} {}", w.step(), w.cur.x);
    let mut w = Walk { cur: &one, next: &two };
    println!("{} {}", w.matched(), w.cur.x);
    let mut w = Walk { cur: &one, next: &two };
    println!("{}", w.hopped());

    let lists = [[1u64, 2], [3, 4]];
    let mut list: &[u64; 2] = &lists[0];
    let head = &list[0];
    list = &lists[1];
    println!("{} {}", head, list[0]);

    let mut pair = (&one, 0u64);
    let held = &pair.0.x;
    pair.0 = &two;
    pair.1 += 1;
    println!("{} {} {}", held, pair.0.x, pair.1);
}
