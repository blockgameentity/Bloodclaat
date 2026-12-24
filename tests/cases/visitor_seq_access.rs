trait Seq {
    fn next_item(&mut self) -> Option<u64>;
}

trait Visitor {
    type Value;
    fn visit_seq<A: Seq>(self, seq: A) -> Result<Self::Value, String>;
}

struct Summer;
impl Visitor for Summer {
    type Value = u64;
    fn visit_seq<A: Seq>(self, mut seq: A) -> Result<u64, String> {
        let mut total = 0;
        while let Some(v) = seq.next_item() {
            total += v;
        }
        Ok(total)
    }
}

struct De { items: Vec<u64>, at: usize, depth: u8 }

struct Access<'a> { de: &'a mut De }

impl<'a> Access<'a> {
    fn new(de: &'a mut De) -> Self {
        Access { de }
    }
}

impl<'a> Seq for Access<'a> {
    fn next_item(&mut self) -> Option<u64> {
        let v = self.de.items.get(self.de.at).copied();
        self.de.at += 1;
        v
    }
}

impl De {
    fn end(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn any<V: Visitor>(&mut self, visitor: V) -> Result<V::Value, String> {
        self.depth -= 1;
        let ret = visitor.visit_seq(Access::new(self));
        self.depth += 1;
        match (ret, self.end()) {
            (Ok(ret), Ok(())) => Ok(ret),
            (Err(err), _) | (_, Err(err)) => Err(err),
        }
    }
}

fn main() {
    let mut de = De { items: vec![3, 4, 5], at: 0, depth: 5 };
    println!("{:?} {} {}", de.any(Summer), de.at, de.depth);
}
