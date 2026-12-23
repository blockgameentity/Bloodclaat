//! Every corner of `format!`: specs, numbers, floats, escapes, `Debug` and the crate's own impls.
use std::fmt::{self, Write};

#[derive(Debug, Clone, Copy)]
pub struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
pub struct Unit;

#[derive(Debug)]
pub struct Pair(u8, String);

#[derive(Debug)]
pub enum Shape {
    Empty,
    Dot(Point),
    Line { from: Point, to: Point, label: char },
    Many(Vec<Point>, Option<char>),
}

pub struct Hex(u32);

impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let width = if f.alternate() { 8 } else { 4 };
        write!(f, "0x{:0w$x}", self.0, w = width)
    }
}

pub struct Name(String);

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.0)
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Name").field("text", &self.0).field("len", &self.0.len()).finish()
    }
}

pub struct List(Vec<u8>);

impl fmt::Debug for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.0.iter()).finish()
    }
}

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut t = f.debug_tuple("List");
        t.field(&self.0.len());
        t.finish()
    }
}

fn integers(out: &mut String) {
    let a: i32 = -42;
    let b: u8 = 200;
    let c: i64 = i64::MIN;
    let d: u64 = u64::MAX;
    let _ = write!(out, "[{a}][{a:5}][{a:<5}][{a:^5}][{a:>5}][{a:05}][{a:+}][{b:+06}][{a:*^9}]\n");
    let _ = write!(out, "[{a:x}][{a:#X}][{a:o}][{a:#b}][{b:#010x}][{b:#6o}][{c}][{d}][{c:x}][{d:?}]\n");
    let _ = write!(out, "[{a:8?}][{b:x?}][{b:#X?}][{a:e}][{b:E}][{:.1e}][{:e}][{d:.3e}]\n", 1250u32, 1000u64);
}

fn floats(out: &mut String) {
    let values: [f64; 14] = [0.0, -0.0, 1.0, -1.5, 0.1, 2.5, 100.0, 1e-7, 1e-5, 1e-4, 9.9e-5, 1e16, 123456789.125, f64::MAX];
    for v in values {
        let _ = write!(out, "{v} {v:?} {v:.0} {v:.3} {v:+.1} {v:10.2}| {v:e} {v:.2E}\n");
    }
    let _ = write!(out, "{} {:?} {} {}\n", 0.1 + 0.2, f64::MIN_POSITIVE, f64::from_bits(1), 1.0 / 3.0);
    let _ = write!(out, "{} {:?} {:05} [{:>6}]\n", f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::NAN);
    let s: f32 = 0.1;
    let t: f32 = 16777216.0;
    let _ = write!(out, "{s} {s:?} {t} {:.4} {} {:e}\n", s, 1.0f32 / 3.0, t);
    let _ = write!(out, "{:.20}\n{:010.3} {:<8.3}| {:^+9.2}|\n", 0.1, -3.14159, 2.0f64, 9.995);
}

fn text(out: &mut String) {
    let s = "a\"b'c\\d\n\té\u{7f}\u{301}\u{200b}\u{1F600}\u{0}";
    let _ = write!(out, "{s:?}\n[{:6}][{:>6}][{:^6}|][{:.2}][{:6.1}]\n", "ab", "ab", "ab", "héllo", "xyz");
    let c = 'é';
    let q = '\'';
    let _ = write!(out, "[{c}][{c:?}][{q:?}][{:?}][{c:>3}][{:^5?}]\n", '"', 'x');
    let _ = write!(out, "{{}} $x ${{y}} {0} {1} {0}\n", 1, 2);
    let width = 7;
    let precision = 2;
    let _ = write!(out, "[{0:>1$}][{2:w$.precision$}][{v:>width$}]\n", 5, width, 1.23456, w = width, v = "r");
    let _ = write!(out, "[{:.*}][{}]\n", precision + 1, 1.23456, 2);
}

fn structures(out: &mut String) {
    let p = Point { x: 1, y: -2 };
    let shapes = vec![
        Shape::Empty,
        Shape::Dot(p),
        Shape::Line { from: p, to: Point { x: 3, y: 4 }, label: 'q' },
        Shape::Many(vec![p], Some('z')),
        Shape::Many(Vec::new(), None),
    ];
    for s in &shapes {
        let _ = write!(out, "{s:?}\n");
    }
    let _ = write!(out, "{:#?}\n", shapes);
    let _ = write!(out, "{:?} {:?} {:?}\n", Unit, Pair(3, "x".to_string()), (p,));
    let letters: [char; 3] = ['a', 'b', '\n'];
    let nested: Option<Result<u8, String>> = Some(Err("no".to_string()));
    let _ = write!(out, "{:?} {:?} {:?}\n", letters, (1u8, "two", 'c', 4.0), nested);
    let _ = write!(out, "{:5?} {:#?}\n", Some(7u8), (1i32, ()));
}

fn impls(out: &mut String) {
    let h = Hex(255);
    let n = Name("Ada".to_string());
    let _ = write!(out, "{h} {h:#}\n[{n:>6}][{n}]\n{n:?}\n{n:#?}\n");
    let l = List(vec![1, 2, 3]);
    let _ = write!(out, "{l:?} {l} {l:#?}\n");
    let mut s = String::new();
    let _ = writeln!(s, "{}-{}", h.to_string(), 5.to_string());
    let _ = s.write_str("end");
    let _ = s.write_char('!');
    let _ = writeln!(s);
    out.push_str(&s);
    out.push_str(&format!("{}{}{}", "p", 'q', true));
}

pub fn run() -> String {
    let mut out = String::new();
    integers(&mut out);
    floats(&mut out);
    text(&mut out);
    structures(&mut out);
    impls(&mut out);
    out
}
