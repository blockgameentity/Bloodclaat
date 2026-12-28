//! An element of a list in what a call lends, answered as a reference: protobuf's
//! `fn index(&self) -> &FieldIndex { &self.file_descriptor.common().fields[self.index] }`. Blood lets a view of it leave the
//! function only from a place that has a name, as it does with a field alone.
#[derive(Debug)]
struct Named {
    name: String,
    parts: Vec<u32>,
}

struct Common {
    list: Vec<Named>,
    rows: Vec<Vec<Named>>,
}

struct File {
    common: Common,
}

struct Field {
    file: File,
    at: usize,
}

impl File {
    fn common(&self) -> &Common {
        &self.common
    }
    fn named(&self, at: usize) -> &Named {
        &self.common().list[at]
    }
}

impl Field {
    fn index(&self) -> &Named {
        &self.file.common().list[self.at]
    }
    fn name(&self) -> &String {
        &self.file.common().list[self.at].name
    }
    fn cell(&self, row: usize) -> &Named {
        &self.file.common().rows[row][self.at]
    }
    fn count(&self) -> usize {
        self.file.common().list[self.at].parts.len()
    }
}

fn named(name: &str, parts: Vec<u32>) -> Named {
    Named { name: name.to_string(), parts }
}

fn main() {
    let list = vec![named("a", vec![1]), named("b", vec![2, 3])];
    let rows = vec![vec![named("c", vec![]), named("d", vec![4])], vec![named("e", vec![]), named("f", vec![5])]];
    let field = Field { file: File { common: Common { list, rows } }, at: 1 };
    println!("{:?} {} {}", field.index(), field.name(), field.count());
    println!("{:?} {:?}", field.cell(0), field.cell(1).name);
    println!("{:?}", field.file.named(0));
}
