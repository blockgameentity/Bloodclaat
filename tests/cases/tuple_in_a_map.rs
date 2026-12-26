// A tuple taken apart where a map lends it.
use std::collections::HashMap;
type Key = (String, String, u32);
struct Chosen {
    keys: HashMap<String, Key>,
}
impl Chosen {
    fn line(&self, name: &str) -> Option<String> {
        if let Some((id, source, count)) = self.keys.get(name) {
            return Some(format!("{id} {source} {count}"));
        }
        None
    }
    fn longest(&self, names: &[&str]) -> usize {
        let mut most = 0;
        for name in names {
            if let Some((id, src, _)) = self.keys.get(*name) {
                most = most.max(id.len() + src.len());
            }
        }
        most
    }
}
fn main() {
    let mut keys = HashMap::new();
    keys.insert("a".to_string(), ("one".to_string(), "src".to_string(), 3));
    keys.insert("b".to_string(), ("three".to_string(), "lib".to_string(), 4));
    let chosen = Chosen { keys };
    println!("{:?} {:?}", chosen.line("a"), chosen.line("c"));
    println!("{}", chosen.longest(&["a", "b", "c"]));
}
