//! `serde_json::from_slice` and `from_str` into a struct: numbers, text the struct owns, looked at
//! after the bytes are gone, and malformed input.
//@ gaps-in: memchr serde serde_core serde_json

use serde::Deserialize;

#[derive(Deserialize)]
struct Song {
    title: String,
    plays: u32,
    offset: i64,
    ratio: f64,
    tags: Vec<String>,
}

fn song(text: &str) -> Result<Song, String> {
    let bytes: Vec<u8> = text.as_bytes().to_vec();
    serde_json::from_slice::<Song>(&bytes).map_err(|e| e.to_string())
}

fn show(how: &str, song: Result<Song, String>) {
    match song {
        Ok(s) => println!("{how} {} {} {} {} [{}]", s.title, s.plays, s.offset, s.ratio, s.tags.join("+")),
        Err(e) => println!("{how} refused: {e}"),
    }
}

fn main() {
    let texts = [
        r#"{"title": "one", "plays": 3, "offset": -12, "ratio": 0.5, "tags": ["a", "b\n", "é"]}"#,
        r#"{"ratio": 2e3, "title": "tab\there é", "plays": 0, "offset": 9, "extra": [1, {"a": null}], "tags": []}"#,
        r#"{"title": "cut""#,
        r#"{"title": "two", "plays": 1, "offset": 0, "ratio": 1, "tags": ["x",]}"#,
    ];
    for text in texts {
        show("slice", song(text));
        show("str", serde_json::from_str::<Song>(text).map_err(|e| e.to_string()));
    }
}
