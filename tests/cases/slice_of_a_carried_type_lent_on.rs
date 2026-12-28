//! A list handed on as `&[Self::Value]` by a method that answers a slice of it: protobuf's `data_enum_values`.
trait Kind {
    type Value;
    fn numbers(values: &[Self::Value]) -> &[i32];
    fn count(values: &[Self::Value]) -> usize {
        values.len()
    }
}

trait Item: Sized {
    type Of: Kind<Value = Self>;
}

trait Lists {
    fn numbers(&self) -> &[i32];
    fn count(&self) -> usize;
}

impl<V: Item> Lists for Vec<V> {
    fn numbers(&self) -> &[i32] {
        V::Of::numbers(&self)
    }
    fn count(&self) -> usize {
        V::Of::count(self)
    }
}

struct Whole;
struct Text;

impl Kind for Whole {
    type Value = i32;
    fn numbers(values: &[i32]) -> &[i32] {
        values
    }
}

impl Kind for Text {
    type Value = String;
    fn numbers(values: &[String]) -> &[i32] {
        panic!("{} texts are no numbers", values.len())
    }
}

impl Item for i32 {
    type Of = Whole;
}

impl Item for String {
    type Of = Text;
}

fn main() {
    let mut list = vec![3, 4, 5];
    println!("{:?} {}", list.numbers(), list.count());
    list.push(6);
    println!("{:?} {}", list.numbers(), Lists::numbers(&list).iter().sum::<i32>());
    let texts = vec!["a".to_string(), "b".to_string()];
    println!("{}", texts.count());
}
