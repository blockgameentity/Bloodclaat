//! `as_mut()` opened by `if let`, `match`, `let else` or `?` changes what the `Option` holds.
struct Ux {
    active: Option<Vec<u32>>,
    hits: Option<u32>,
}

impl Ux {
    fn note(&mut self, n: u32) {
        if let Some(v) = self.active.as_mut() {
            v.push(n);
        }
        match self.hits.as_mut() {
            Some(h) => *h += n,
            None => self.hits = Some(n),
        }
    }

    fn twice(&mut self) {
        let Some(v) = self.active.as_mut() else { return };
        let more = v.clone();
        v.extend(more);
    }
}

fn first(slot: &mut Option<Vec<u32>>) -> Option<usize> {
    let table = slot.as_mut()?;
    table.push(0);
    Some(table.len())
}

pub fn run() -> String {
    let mut ux = Ux { active: Some(Vec::new()), hits: None };
    ux.note(2);
    ux.note(3);
    ux.twice();
    let mut none = None;
    let a = first(&mut none);
    let b = first(&mut ux.active);
    format!("{:?} {:?} {a:?} {b:?}", ux.active, ux.hits)
}
