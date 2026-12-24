// A boxed iterator whose chain names its functions instead of writing closures: what the first takes
// says what the source yields, where the source is a method's chain and its type does not.
#[derive(Debug)]
struct Value(u32);
enum Item { Value(Value), Other }
impl Item { fn as_value(&self) -> Option<&Value> { match self { Item::Value(v) => Some(v), _ => None } } }
struct Array { values: Vec<Item> }
impl Array {
    fn iter(&self) -> Box<dyn Iterator<Item = &Value> + '_> { Box::new(self.iter_values()) }
    fn iter_values(&self) -> impl Iterator<Item = &Value> { self.values.iter().filter_map(Item::as_value) }
}
fn possible() -> impl Iterator<Item = String> { ["true", "false"].iter().copied().map(owned) }
fn owned(s: &str) -> String { s.to_string() }
fn boxed() -> Option<Box<dyn Iterator<Item = String>>> { Some(Box::new(possible())) }
fn main() {
    let a = Array { values: vec![Item::Value(Value(1)), Item::Other, Item::Value(Value(3))] };
    for v in a.iter() { println!("{v:?}"); }
    for v in boxed().unwrap() { println!("{v}"); }
}
