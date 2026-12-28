//! `let output = transmute(self); output`, as yoke's derive writes for a type that borrows: the parameter itself is
//! lent on, and what is changed in it later is seen by who asks again.
trait Yokeable<'a> {
    type Output: 'a;
    fn transform(&'a self) -> &'a Self::Output;
    fn renamed(&'a self, loud: bool) -> &'a Self::Output;
}

#[derive(Debug, Clone)]
struct Map {
    keys: Vec<u8>,
    name: String,
}

#[derive(Debug, Clone)]
struct Loud {
    name: String,
}

impl<'a> Yokeable<'a> for Map {
    type Output = Map;

    fn transform(&'a self) -> &'a Map {
        let output = unsafe { std::mem::transmute::<&'a Map, &'a Map>(self) };
        output
    }

    fn renamed(&'a self, _loud: bool) -> &'a Map {
        let output = self;
        output
    }
}

impl<'a> Yokeable<'a> for Loud {
    type Output = Loud;

    fn transform(&'a self) -> &'a Loud {
        println!("transform");
        let output = self;
        output
    }

    fn renamed(&'a self, loud: bool) -> &'a Loud {
        if loud {
            println!("renamed");
        }
        let output = self;
        output
    }
}

fn main() {
    let mut map = Map { keys: vec![1, 2], name: "m".to_string() };
    println!("{:?} {}", map.transform().keys, map.renamed(true).name);
    map.keys.push(3);
    println!("{:?}", map.transform().keys);
    let loud = Loud { name: "l".to_string() };
    println!("{} {}", loud.transform().name, loud.renamed(true).name);
}
