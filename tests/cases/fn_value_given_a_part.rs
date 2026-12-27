// What a `fn` value makes of a part of a list is its own, though Blood takes it for lent by the list: walked at
// once, kept in a local and answered.
pub struct Ops {
    twice: fn(&[u32]) -> Vec<u32>,
    ends: fn(&[u32]) -> Option<(u32, String)>,
    sum: fn(&[u32]) -> u32,
}

fn doubled(list: &[u32]) -> Vec<u32> {
    list.iter().map(|x| x * 2).collect()
}

fn ends(list: &[u32]) -> Option<(u32, String)> {
    Some((*list.first()?, format!("{:?}", list.last()?)))
}

fn sum(list: &[u32]) -> u32 {
    list.iter().sum()
}

impl Ops {
    fn run(&self, list: &[u32]) -> Vec<u32> {
        let mut out = Vec::new();
        for x in (self.twice)(&list[..2]) {
            out.push(x + 1);
        }
        out
    }

    fn rest(&self, list: &[u32]) -> Vec<u32> {
        let mut made = (self.twice)(&list[1..]);
        made.push((self.sum)(&list[1..]));
        made
    }

    fn last(&self, list: &[u32]) -> Option<(u32, String)> {
        (self.ends)(&list[1..])
    }
}

pub fn run() -> String {
    let ops = Ops { twice: doubled, ends, sum };
    let list = vec![3, 5, 8];
    format!("{:?} {:?} {:?} {:?} {:?}", ops.run(&list), ops.rest(&list), ops.last(&list), (ops.ends)(&list[3..]), list)
}
