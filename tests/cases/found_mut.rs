struct Entry {
    id: u32,
    heard: bool,
}

struct Registry {
    entries: Vec<Entry>,
}

impl Registry {
    fn apply(&mut self, id: u32) -> Option<bool> {
        let entry = self.entries.iter_mut().find(|e| e.id == id)?;
        if entry.heard {
            return Some(false);
        }
        entry.heard = true;
        Some(true)
    }
}

impl Registry {
    fn forget(&mut self) -> u32 {
        let first = self.entries.iter_mut().find(|e| e.heard).unwrap();
        first.heard = false;
        let Some(again) = self.entries.iter_mut().find(|e| !e.heard) else {
            return 0;
        };
        again.id += 10;
        again.id
    }
}

pub fn run() -> String {
    let mut r = Registry { entries: vec![Entry { id: 1, heard: false }] };
    let a = r.apply(1);
    let b = r.apply(1);
    let c = r.apply(2);
    let d = r.forget();
    format!("{a:?} {b:?} {c:?} {d} {}", r.entries[0].id)
}
