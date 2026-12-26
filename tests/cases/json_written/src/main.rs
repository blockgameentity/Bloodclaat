//@ gaps-in: serde_json
//@ gaps-in: serde_core
//@ gaps-in: indexmap
//@ gaps-in: hashbrown
//@ gaps-in: equivalent
//@ gaps-in: foldhash
//@ gaps-in: memchr
//@ gaps-in: itoa
//@ gaps-in: zmij
//! What `json!` makes is written as serde_json writes it with `preserve_order`: keys as they came.
use serde_json::{json, Map, Value};

fn data(enabled: bool, reason: Option<&str>) -> Value {
    let mut data = json!({
        "type": "oidc",
        "enabled": enabled,
        "auto": null,
    });
    if let Some(reason) = reason {
        data["reason"] = Value::String(reason.to_string());
    }
    data
}

fn main() {
    let name = String::from("zürich \"x\" \\ \n\u{1}");
    let v = json!({
        "z": [data(true, None), data(false, Some("off\tnow"))],
        "a": { "name": name, "count": 3, "minus": -7, "part": 1.5, "whole": 2.0, "none": {} , "list": [] },
        "m": u64::MAX,
    });
    println!("{}", v.to_string());
    println!("{v}");
    println!("{}", serde_json::to_string(&v).unwrap());
    println!("{}", String::from_utf8(serde_json::to_vec(&v["z"][1]).unwrap()).unwrap());
    println!("{v:#}");
    let mut other = data(true, Some("first"));
    other["reason"] = json!("second");
    other["added"] = json!({ "k": [1, 2] });
    other["type"] = Value::Null;
    println!("{other}");
    let mut map = Map::new();
    map.insert("y".to_string(), Value::Bool(true));
    map.insert("b".to_string(), Value::from("t"));
    println!("{}", Value::Object(map));
}
