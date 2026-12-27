// `Debug` of a struct that holds a `&mut dyn`, written by hand and derived, as protobuf's `ReflectMapMut`.
use std::collections::HashMap;
use std::fmt::{self, Debug};

trait Table: Debug + 'static {
    fn size(&self) -> usize;
    fn wipe(&mut self);
}

#[derive(Debug, Default)]
struct Words {
    by_name: HashMap<u32, String>,
}

impl Table for Words {
    fn size(&self) -> usize { self.by_name.len() }
    fn wipe(&mut self) { self.by_name.clear() }
}

#[derive(Debug)]
struct Row {
    cells: Vec<u8>,
}

impl Table for Row {
    fn size(&self) -> usize { self.cells.len() }
    fn wipe(&mut self) { self.cells.clear() }
}

struct TableMut<'a> {
    map: &'a mut dyn Table,
}

impl<'a> fmt::Debug for TableMut<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { Debug::fmt(&self.map, f) }
}

impl<'a> TableMut<'a> {
    fn wipe(&mut self) { self.map.wipe() }
}

#[derive(Debug)]
struct Named<'a> {
    name: &'static str,
    table: &'a mut dyn Table,
}

impl<'a> Named<'a> {
    fn size(&self) -> usize { self.table.size() }
}

struct Closing<'a> {
    table: &'a mut dyn Table,
}

impl<'a> Drop for Closing<'a> {
    fn drop(&mut self) {
        println!("closing {:?}", self.table);
        self.table.wipe();
    }
}

fn main() {
    let mut map = Words::default();
    map.by_name.insert(1, "one".to_string());
    let mut row = Row { cells: vec![1, 2] };
    {
        let mut t = TableMut { map: &mut map };
        println!("{:?}", t);
        t.wipe();
        println!("{:?}", t);
    }
    map.by_name.insert(2, "two".to_string());
    {
        let n = Named { name: "row", table: &mut row };
        println!("{:?} {}", n, n.size());
        println!("{:#?}", n);
    }
    {
        let c = Closing { table: &mut map };
        println!("{}", c.table.size());
    }
    println!("{} {:?}", map.size(), map);
    let mut t = TableMut { map: &mut row };
    t.wipe();
    println!("{:#?}", t);
    println!("{} {:?}", map.size(), row);
}
