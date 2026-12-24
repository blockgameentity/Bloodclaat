use std::sync::Mutex;

struct Rec { touched: u32, stream: Vec<u32>, rows: Vec<Row> }
struct Row { cfa: u32 }

impl Rec {
    fn touch(&mut self) { self.touched += 1; }
    fn stream_mut(&mut self) -> &mut Vec<u32> {
        self.touch();
        &mut self.stream
    }
    fn row_mut(&mut self, i: usize) -> &mut Row {
        self.touched += 100;
        &mut self.rows[i]
    }
}

static HELD: Mutex<Option<Rec>> = Mutex::new(None);

fn record(r: &mut Rec, x: u32) {
    r.stream_mut().push(x);
    r.stream_mut().extend(vec![x + 1, x + 2]);
    r.row_mut(0).cfa = x;
    r.row_mut(0).cfa += 1;
}

fn locked(m: &Mutex<Rec>) {
    let mut held = m.lock().unwrap();
    held.stream_mut().push(77);
}

pub fn run() -> String {
    let mut r = Rec { touched: 0, stream: Vec::new(), rows: vec![Row { cfa: 0 }] };
    record(&mut r, 5);
    let m = Mutex::new(r);
    locked(&m);
    let r = m.lock().unwrap();
    format!("{} {:?} {}", r.touched, r.stream, r.rows[0].cfa)
}
