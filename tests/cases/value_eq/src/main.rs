//@ gaps-in: serde_json
//@ gaps-in: serde_core
//@ gaps-in: indexmap
//@ gaps-in: hashbrown
//@ gaps-in: equivalent
//@ gaps-in: foldhash
//@ gaps-in: memchr
//@ gaps-in: itoa
//@ gaps-in: zmij
//! Two `Value`s are the same with `preserve_order` whatever order their keys came in, as
//! indexmap's `eq` looks each key up in the other; a list's order counts.
use serde_json::{json, Value};

fn main() {
    let one = json!({ "a": 1, "b": [true, null, "x"], "c": { "d": 1.5, "e": {} } });
    let turned: Value = serde_json::from_str(r#"{"c":{"e":{},"d":1.5},"b":[true,null,"x"],"a":1}"#).unwrap();
    println!("{one} {turned}");
    println!("{} {}", one == turned, one != turned);
    println!("{}", one == json!({ "a": 1, "b": ["x", null, true], "c": { "d": 1.5, "e": {} } }));
    println!("{}", one == json!({ "a": 1, "b": [true, null, "x"] }));
    println!("{}", one == json!({ "a": 1, "b": [true, null, "x"], "c": { "d": 1.5, "f": {} } }));
    println!("{} {}", one["c"] == turned["c"], one["a"] == turned["c"]);
    println!("{}", one.as_object() == turned.as_object());
    assert_eq!(one["b"], turned["b"]);
}
