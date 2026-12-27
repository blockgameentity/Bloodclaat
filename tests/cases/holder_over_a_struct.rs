//! A struct made over a `&mut` of a struct of the program, and one whose making may fail: each takes the value, and it
//! comes back, also when the making fails.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    text: String,
    lines: Vec<u32>,
    at: Place,
    title: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Place {
    line: u32,
    wide: bool,
}

pub struct Pen<'a> {
    sheet: &'a mut Sheet,
    ink: u32,
}

impl<'a> Pen<'a> {
    pub fn new(sheet: &'a mut Sheet) -> Self {
        sheet.at.line += 1;
        Pen { sheet, ink: 2 }
    }
    pub fn checked(sheet: &'a mut Sheet, ink: u32) -> Result<Pen<'a>, String> {
        sheet.lines.push(ink);
        if ink == 0 {
            return Err(format!("no ink at {}", sheet.lines.len()));
        }
        Ok(Pen { sheet, ink })
    }
    pub fn write(&mut self, text: &str) {
        self.sheet.text.push_str(text);
        self.ink -= 1;
    }
}

pub struct Line<'a> {
    out: &'a mut String,
}

impl<'a> Line<'a> {
    pub fn open(out: &'a mut String, mark: &str) -> Result<Line<'a>, usize> {
        out.push('<');
        if mark.is_empty() {
            return Err(out.len());
        }
        out.push_str(mark);
        Ok(Line { out })
    }
    pub fn close(self) {
        self.out.push('>');
    }
}

fn lines(out: &mut String, marks: &[&str]) -> Result<(), usize> {
    for mark in marks {
        let line = Line::open(out, mark)?;
        line.close();
    }
    Ok(())
}

fn draw(sheet: &mut Sheet, ink: u32) -> Result<u32, String> {
    let mut pen = Pen::checked(sheet, ink)?;
    pen.write("d");
    let left = pen.ink;
    Ok(left)
}

pub fn run() -> String {
    let mut sheet = Sheet { title: Some("t".into()), ..Sheet::default() };
    for word in ["a", "b", "c"] {
        let mut pen = Pen::new(&mut sheet);
        pen.write(word);
    }
    let drawn = (draw(&mut sheet, 4), draw(&mut sheet, 0), draw(&mut sheet, 1));
    let mut out = String::from("o");
    let told = (lines(&mut out, &["x", "yy"]), lines(&mut out, &["z", "", "w"]));
    format!("{sheet:?} {drawn:?} {out} {told:?}")
}
