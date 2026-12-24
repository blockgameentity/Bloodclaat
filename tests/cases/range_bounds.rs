use std::ops::{Bound, RangeBounds};

struct Span {
    from: usize,
    to: Option<usize>,
}

impl RangeBounds<usize> for Span {
    fn start_bound(&self) -> Bound<&usize> {
        Bound::Included(&self.from)
    }
    fn end_bound(&self) -> Bound<&usize> {
        match &self.to {
            Some(t) => Bound::Excluded(t),
            None => Bound::Unbounded,
        }
    }
}

fn shown(b: Bound<&usize>) -> String {
    match b {
        Bound::Included(n) => format!("[{n}"),
        Bound::Excluded(n) => format!("({n}"),
        Bound::Unbounded => "..".to_string(),
    }
}


pub fn run() -> String {
    let s = Span { from: 3, to: Some(9) };
    let open = Span { from: 1, to: None };
    let mut out = format!("{} {}", shown(s.start_bound()), shown(s.end_bound()));
    out += &format!(" {}", shown(open.end_bound()));
    out
}
