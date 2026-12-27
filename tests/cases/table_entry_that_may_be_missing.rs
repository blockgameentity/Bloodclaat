// A list of optional tables asked twice, for the place and for what stands there: zune_jpeg's `check_tables`.
struct Table {
    codes: Vec<u16>,
}

struct Decoder {
    tables: [Option<Table>; 3],
    wanted: Vec<usize>,
}

impl Decoder {
    fn check(&self) -> Result<usize, String> {
        let mut n = 0;
        for &at in &self.wanted {
            let table = self
                .tables
                .get(at)
                .ok_or_else(|| format!("no place {at}"))?
                .as_ref()
                .ok_or_else(|| format!("no table {at}"))?;
            n += table.codes.len();
        }
        for &at in &self.wanted {
            let _ = self.tables.get(at).ok_or_else(|| format!("no place {at}"))?.as_ref().ok_or("none")?;
        }
        Ok(n)
    }
}

fn main() {
    let mut decoder = Decoder { tables: [Some(Table { codes: vec![1, 2] }), None, None], wanted: vec![0, 0] };
    println!("{:?}", decoder.check());
    decoder.wanted.push(1);
    println!("{:?}", decoder.check());
    decoder.wanted[2] = 9;
    println!("{:?}", decoder.check());
}
