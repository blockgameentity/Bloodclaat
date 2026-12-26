//! Types read out of a `serde_json::Value`: its lists and maps are walked by readers that own what they give.
//@ gaps-in: memchr
//@ gaps-in: serde
//@ gaps-in: serde_core
//@ gaps-in: serde_json
//@ gaps-in: itoa
//@ gaps-in: zmij
use serde::Deserialize;
use serde_json::{from_value, json, Value};

#[derive(Debug, Default, Deserialize)]
struct Word {
    #[serde(default)]
    text: String,
    #[serde(default)]
    start: u64,
    sung: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct Song {
    id: String,
    words: Vec<Word>,
    rows: Vec<Vec<i32>>,
    note: Option<String>,
    kind: Kind,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Plain,
    Count(u32),
    Pair(u8, String),
    Named { name: String, level: f64 },
}

fn show(value: Value) {
    match from_value::<Song>(value) {
        Ok(song) => println!("{song:?}"),
        Err(e) => println!("error: {e}"),
    }
}

fn main() {
    show(json!({"id": "a", "words": [{"text": "one", "start": 4, "sung": true}, {}], "rows": [[1, -2], [], [3]], "note": "n\"q", "kind": "plain"}));
    show(json!({"id": "b", "words": [], "rows": [], "kind": {"count": 7}, "other": [1, {"x": null}]}));
    show(json!({"id": "c", "words": [], "rows": [], "note": null, "kind": {"pair": [9, "nine"]}}));
    show(json!({"id": "d", "words": [], "rows": [], "kind": {"named": {"name": "x", "level": 1.5}}}));
    // A struct is also read from a list.
    show(json!(["e", [["w", 1, null]], [[5]], null, "plain"]));
    // What is wrong, in Rust's words.
    show(json!({"id": 5, "words": [], "rows": [], "kind": "plain"}));
    show(json!({"id": "f", "words": "none", "rows": [], "kind": "plain"}));
    show(json!({"id": "f", "words": [{"start": -1}], "rows": [], "kind": "plain"}));
    show(json!({"id": "f", "words": [], "rows": [["x"]], "kind": "plain"}));
    show(json!({"id": "f", "words": [], "rows": []}));
    show(json!({"id": "f", "words": [], "rows": [], "kind": "loud"}));
    show(json!({"id": "f", "words": [], "rows": [], "kind": {"pair": [1]}}));
    show(json!({"id": "f", "words": [], "rows": [], "kind": {"pair": [1, "a", 2]}}));
    show(json!(["e", []]));
    show(json!(["e", [], [], null, "plain", 1]));
    show(json!(true));
    println!("{:?}", from_value::<Vec<Option<u8>>>(json!([1, null, 255])).unwrap());
    println!("{:?}", from_value::<Vec<u8>>(json!([1, 256])).map_err(|e| e.to_string()));
    println!("{:?}", from_value::<(bool, char, String)>(json!([true, "c", "s"])).unwrap());
}
