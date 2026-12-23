mod parts {
    #[derive(Clone, Copy)]
    pub enum Which {
        First,
        Last,
    }

    pub struct Table {
        ctrl: Vec<u8>,
        items: usize,
        pub at: usize,
        rows: [u32; 4],
    }

    impl Table {
        pub fn new() -> Self {
            Table { ctrl: vec![0; 3], items: 0, at: 1, rows: [0; 4] }
        }
        pub fn items_mut(&mut self) -> &mut usize {
            &mut self.items
        }
        pub fn ctrl(&mut self, i: usize) -> &mut u8 {
            &mut self.ctrl[i]
        }
        pub fn row(&mut self, i: usize) -> &mut u32 {
            &mut self.rows[i]
        }
        /// Indexes worked out from a field, a cast and an enum.
        pub fn flag(&mut self) -> &mut u8 {
            &mut self.ctrl[usize::from(self.at as u16)]
        }
        pub fn near(&mut self, i: usize) -> &mut u32 {
            &mut self.rows[i + self.at]
        }
        pub fn pick(&mut self, which: Which) -> &mut u32 {
            &mut self.rows[which as usize]
        }
        pub fn bytes(&mut self) -> &mut Vec<u8> {
            &mut self.ctrl
        }
        pub fn show(&self) -> String {
            format!("{:?} {} {:?}", self.ctrl, self.items, self.rows)
        }
    }
}

struct Outer {
    table: parts::Table,
}

impl Outer {
    fn count(&mut self) -> &mut usize {
        self.table().items_mut()
    }
    fn table(&mut self) -> &mut parts::Table {
        &mut self.table
    }
}

fn main() {
    let mut o = Outer { table: parts::Table::new() };
    *o.table().items_mut() += 2;
    *o.table().ctrl(1) = 7;
    let i = 2;
    *o.table().row(i) += 5;
    o.table().bytes().push(9);
    let n = o.table().items_mut();
    *n *= 10;
    let r = o.table().row(2);
    *r += 1;
    *o.count() += 3;
    *o.table().flag() += 1;
    *o.table().flag() <<= 2;
    o.table.at = 2;
    *o.table().near(1) += 40;
    *o.table().pick(parts::Which::Last) += 9;
    *o.table().pick(parts::Which::First) += 8;
    println!("{}", o.table.show());
}
