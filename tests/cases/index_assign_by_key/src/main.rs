//@ gaps-in: jmap
use jmap::{Map, Value};

fn say(n: &mut u32) -> Value {
    println!("value {n}");
    *n += 1;
    Value::Num(*n)
}

fn main() {
    let mut n = 0;
    let mut v = Value::Object(Map::new());
    v["b"] = say(&mut n);
    v["a"] = say(&mut n);
    v["b"] = say(&mut n);
    println!("{v:?}");
    let name = String::from("d");
    v[&name] = Value::Text(String::from("first"));
    v[name] = say(&mut n);
    let mut empty = Value::Null;
    empty["x"] = say(&mut n);
    println!("{v:?}");
    println!("{empty:?}");
    let mut deep = Value::Null;
    deep["a"]["b"]["c"] = say(&mut n);
    deep["a"]["d"] = say(&mut n);
    let key = String::from("a");
    deep[&key]["b"]["c"] = say(&mut n);
    deep["z"][&key] = Value::Text(key.clone());
    println!("{deep:?}");
    let mut list = Value::List(vec![say(&mut n), Value::Null]);
    list[0] = say(&mut n);
    let at = 1;
    list[at]["in"] = say(&mut n);
    list[1]["in"] = say(&mut n);
    let mut held = Value::Null;
    held["list"] = list;
    held["list"][0] = say(&mut n);
    println!("{held:?}");
    let mut text = Value::Text(String::from("s"));
    text["k"] = say(&mut n);
    println!("{text:?}");
}
