use std::collections::{BTreeMap, HashMap};

struct Block {
    memory: u64,
    used: u32,
}

struct Pool {
    blocks: BTreeMap<u32, Block>,
    lists: HashMap<u32, Vec<u32>>,
    seen: u32,
}

impl Block {
    fn place(&mut self, n: u32) -> Option<u32> {
        if self.used + n > 10 {
            return None;
        }
        self.used += n;
        Some(self.used - n)
    }
}

impl Pool {
    fn first(&mut self, key: u32, n: u32) -> Option<u64> {
        if let Some(block) = self.blocks.get_mut(&key)
            && let Some(at) = block.place(n)
        {
            return Some(block.memory + u64::from(at));
        }
        None
    }

    fn guarded(&mut self, key: u32) -> u32 {
        if let Some(block) = self.blocks.get_mut(&key)
            && block.used > 2
        {
            block.used -= 1;
            self.seen += 1;
            block.used
        } else {
            99
        }
    }

    fn second(&mut self, on: bool, key: u32) {
        if on
            && let Some(block) = self.blocks.get_mut(&key)
        {
            block.used = 0;
        } else {
            self.seen += 100;
        }
        if on && let Some(list) = self.lists.get_mut(&key) {
            list.push(key);
        }
    }
}

pub fn run() -> String {
    let mut p = Pool { blocks: BTreeMap::new(), lists: HashMap::new(), seen: 0 };
    p.blocks.insert(1, Block { memory: 100, used: 0 });
    p.lists.insert(1, Vec::new());
    let mut out = format!("{:?} {:?} {:?} {:?}\n", p.first(1, 4), p.first(1, 4), p.first(1, 4), p.first(2, 1));
    out += &format!("{} {} {}\n", p.guarded(1), p.guarded(1), p.guarded(2));
    p.second(false, 1);
    out += &format!("{} {}\n", p.blocks[&1].used, p.seen);
    p.second(true, 1);
    p.second(true, 2);
    out += &format!("{} {} {:?} {}\n", p.blocks[&1].used, p.seen, p.lists[&1], p.blocks.len());
    out
}
