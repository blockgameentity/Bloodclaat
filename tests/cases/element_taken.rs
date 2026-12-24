use std::collections::HashMap;
use std::sync::Mutex;

static HELD: Mutex<Vec<Option<u32>>> = Mutex::new(Vec::new());

pub fn run() -> String {
    let mut slots: Vec<Option<String>> = vec![Some("a".to_string()), None];
    let mut queues: Vec<Vec<u32>> = vec![vec![1, 2]];
    let mut named: HashMap<u32, Vec<u32>> = HashMap::new();
    named.insert(7, vec![3]);
    let mut out = String::new();
    for i in 0..3 {
        let slot = slots.get_mut(i).and_then(Option::take);
        let queue = queues.get_mut(i).map(std::mem::take).unwrap_or_default();
        out += &format!("{slot:?} {queue:?}; ");
    }
    let q = named.get_mut(&7).map(std::mem::take);
    out += &format!("{q:?} {:?} {:?} {:?}\n", named.get(&7), slots, queues);
    HELD.lock().unwrap().push(Some(5));
    let had = HELD.lock().unwrap().get_mut(0).and_then(Option::take).is_some();
    let again = HELD.lock().unwrap().get_mut(0).and_then(Option::take).is_some();
    out += &format!("{had} {again}\n");
    out
}
