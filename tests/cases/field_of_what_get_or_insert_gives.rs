// A `&mut` of what `get_or_insert_with` gives, held in a local, changed and answered by a field, as
// clap's ArgMatcher hands out the values that are waiting.
struct Pending {
    id: String,
    raw_vals: Vec<String>,
    trailing_idx: Option<usize>,
}

struct Matcher {
    pending: Option<Pending>,
}

impl Matcher {
    fn pending_values_mut(&mut self, id: &str, trailing_values: bool) -> &mut Vec<String> {
        let pending = self.pending.get_or_insert_with(|| Pending {
            id: id.to_string(),
            raw_vals: Default::default(),
            trailing_idx: None,
        });
        assert_eq!(pending.id, id);
        if trailing_values {
            pending.trailing_idx.get_or_insert(pending.raw_vals.len());
        }
        &mut pending.raw_vals
    }
}

// The answer is dropped, behind another call's work, as clap's parser only makes room.
fn record(m: &mut Matcher, last: &str) {
    if !last.is_empty() {
        m.pending_values_mut("a", true);
        m.pending_values_mut("a", false).push(last.to_string());
    }
}

fn main() {
    let mut m = Matcher { pending: None };
    m.pending_values_mut("a", false).push("one".to_string());
    let vals = m.pending_values_mut("a", true);
    vals.push("two".to_string());
    vals.push("three".to_string());
    m.pending_values_mut("a", true).push("four".to_string());
    let vals = &mut m.pending.as_mut().unwrap().raw_vals;
    vals.push("five".to_string());
    vals.push("six".to_string());
    record(&mut m, "seven");
    let p = m.pending.unwrap();
    println!("{} {:?} {:?}", p.id, p.raw_vals, p.trailing_idx);
}
