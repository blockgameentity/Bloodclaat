// A part that is given, or else the one `self` holds, chosen by a `match` and read in a closure while another field changes.
#[derive(Clone, Copy, Debug)]
struct Field { shift: u32, len: u32 }

impl Field {
    fn read(&self, data: u32) -> u8 { ((data >> self.shift) & ((1 << self.len) - 1)) as u8 }
}

#[derive(Debug)]
struct Fields { r: Field, g: Field, a: Field, name: String }

struct Reader { data: Vec<u32>, at: usize }

impl Reader {
    fn next(&mut self) -> Result<u32, String> {
        self.at += 1;
        self.data.get(self.at - 1).copied().ok_or_else(|| format!("no item {}", self.at))
    }
}

struct Decoder { reader: Reader, fields: Option<Fields>, rows: usize }

fn with_rows<F: FnMut(&mut [u8]) -> Result<(), String>>(buf: &mut [u8], rows: usize, mut f: F) -> Result<(), String> {
    let width = buf.len() / rows;
    for row in buf.chunks_mut(width) { f(row)?; }
    Ok(())
}

impl Decoder {
    fn read(&mut self, buf: &mut [u8], fields: Option<&Fields>) -> Result<usize, String> {
        let rows = self.rows;
        let fields = match fields {
            Some(b) => b,
            None => self.fields.as_ref().unwrap(),
        };
        let reader = &mut self.reader;
        with_rows(buf, rows, |row| {
            for pixel in row.chunks_mut(3) {
                let data = reader.next()?;
                pixel[0] = fields.r.read(data);
                pixel[1] = fields.g.read(data);
                pixel[2] = if fields.a.len != 0 { fields.a.read(data) } else { 0xff };
            }
            Ok(())
        })?;
        Ok(fields.name.len())
    }
}

fn fields(by: u32, a: u32, name: &str) -> Fields {
    Fields { r: Field { shift: 0, len: by }, g: Field { shift: by, len: by }, a: Field { shift: 2 * by, len: a }, name: name.to_string() }
}

fn main() {
    let mut d = Decoder { reader: Reader { data: vec![0x1234, 0xffff, 0x8421, 0x0f0f, 7], at: 0 }, fields: Some(fields(5, 0, "own")), rows: 2 };
    let mut buf = [0u8; 6];
    let n = d.read(&mut buf, None);
    println!("{n:?} {buf:?}");
    println!("{buf:?}");
    let given = fields(4, 3, "given");
    println!("{:?}", d.read(&mut buf, Some(&given)));
    println!("{buf:?} {given:?}");
    let n = d.read(&mut buf, None);
    println!("{n:?} {buf:?}");
}
