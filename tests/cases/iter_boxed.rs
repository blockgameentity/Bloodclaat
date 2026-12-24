struct Values {
    v: Vec<u32>,
}

trait Listed {
    fn listed(&self) -> Option<Box<dyn Iterator<Item = u32> + '_>>;
}

impl Listed for Values {
    fn listed(&self) -> Option<Box<dyn Iterator<Item = u32> + '_>> {
        Some(Box::new(self.v.iter().map(|x| {
            println!("make {x}");
            x * 2
        })))
    }
}

struct Plain;

impl Listed for Plain {
    fn listed(&self) -> Option<Box<dyn Iterator<Item = u32> + '_>> {
        None
    }
}

fn double(x: u32) -> u32 {
    x * 2
}

fn chosen(v: &[u32], doubled: bool) -> Box<dyn Iterator<Item = u32> + '_> {
    if doubled {
        Box::new(v.iter().copied().map(double))
    } else {
        Box::new(v.iter().copied())
    }
}

fn main() {
    let a = Values { v: vec![1, 2, 3] };
    for x in a.listed().into_iter().flatten().take(2) {
        println!("took {x}");
    }
    if let Some(mut it) = a.listed() {
        println!("{:?}", it.next());
        println!("{:?}", it.next());
    }
    println!("{}", Plain.listed().is_none());
    let mut c = chosen(&a.v, true);
    println!("{:?}", c.next());
    let rest: Vec<u32> = c.collect();
    println!("{rest:?}");
    for x in chosen(&a.v, false) {
        println!("plain {x}");
    }
}
