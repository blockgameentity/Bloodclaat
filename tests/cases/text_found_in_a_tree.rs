// A method that answers a text it looks up in a BTreeMap, which hands one out as a copy.
use std::collections::BTreeMap;

pub struct Registry {
    names: BTreeMap<u32, String>,
}

impl Registry {
    pub fn get(&self, id: u32) -> Option<&String> {
        self.names.get(&id)
    }
    pub fn known(&self, id: u32) -> Option<&String> {
        if id > 5 { None } else { self.names.get(&id) }
    }
}

fn named(id: u32, registry: &Registry) -> Result<&str, u32> {
    registry.get(id).map(|x| x.as_str()).ok_or(id)
}

pub fn run() -> String {
    let all = Registry { names: [(1, "one".to_string()), (7, "two".to_string())].into_iter().collect() };
    let long = all.get(7).map(|x| x.len());
    format!("{:?} {:?} {:?} {:?} {:?} {:?}", named(1, &all), named(3, &all), all.get(7), all.known(7), all.known(1), long)
}
