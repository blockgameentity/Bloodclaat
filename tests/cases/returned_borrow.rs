//! Borrows a function answers: of what a `static` made, of an element found through a filter, of a field.
use std::sync::OnceLock;

struct Table { rows: Vec<u32> }

fn table(kind: usize) -> &'static Table {
    static TABLES: [OnceLock<Table>; 2] = [OnceLock::new(), OnceLock::new()];
    TABLES[kind].get_or_init(|| Table { rows: vec![kind as u32 + 1, 9] })
}

fn codes() -> &'static Table {
    static CODES: OnceLock<Table> = OnceLock::new();
    CODES.get_or_init(|| Table { rows: vec![5] })
}

pub enum Fields { Valu { src: Vec<u32> }, Sop(Vec<u32>) }
pub struct Inst { fields: Fields }

fn operands(inst: &Inst) -> &[u32] {
    match &inst.fields {
        Fields::Valu { src } => src,
        Fields::Sop(src) => src,
    }
}

struct El { start: u32, rows: u32 }

fn covering(list: &[El], row: u32) -> impl Iterator<Item = &El> {
    list.iter().filter(move |e| e.start <= row && row < e.start + e.rows)
}

struct Psv { inputs: Vec<El> }

impl Psv {
    fn input_at(&self, row: u32) -> Option<&El> {
        covering(&self.inputs, row).next()
    }
}

#[derive(Clone, Copy)]
struct Id(u32);

struct Builder { out: Vec<u32> }
struct Emitter { title: Option<Id>, helpers: u32 }

impl Emitter {
    fn step(&mut self, b: &mut Builder, has: u32, f: impl FnOnce(&mut Self, &mut Builder)) {
        b.out.push(has);
        f(self, b);
    }
    fn init(&mut self, b: &mut Builder) {
        let Some(var) = self.title else { return };
        let at = self.helpers;
        self.step(b, at, |e, b| {
            e.helpers += 1;
            b.out.push(var.0 + e.helpers);
        })
    }
}

pub fn run() -> String {
    let i = Inst { fields: Fields::Sop(vec![3, 4]) };
    let v = Inst { fields: Fields::Valu { src: vec![8] } };
    let p = Psv { inputs: vec![El { start: 0, rows: 1 }, El { start: 1, rows: 3 }] };
    let mut e = Emitter { title: Some(Id(10)), helpers: 2 };
    let mut b = Builder { out: vec![] };
    e.init(&mut b);
    format!(
        "{:?} {} {:?} {:?} {:?} {:?} {:?}",
        table(1).rows,
        codes().rows[0],
        operands(&i),
        operands(&v),
        p.input_at(2).map(|e| e.start),
        p.input_at(9).map(|e| e.start),
        b.out,
    )
}
