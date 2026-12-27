//! Enums whose variants have named fields, several, one or none: serde's derive writes a visitor of one name
//! for each variant with named fields, in blocks of one function.
//@ gaps-in: memchr serde serde_core serde_json

#[derive(Debug, PartialEq, serde::Deserialize)]
struct Buffer {
    offset: u64,
    size: Option<u64>,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
enum Record {
    Clear,
    Cull(u32),
    Scale(f32, i32),
    Stencil { faces: u32, fail: i32 },
    Enable { first: u32, on: Vec<bool> },
    Bind { first: u32, buffers: Vec<Buffer> },
}

/// The same names again, in another enum of the module.
#[derive(Debug, PartialEq, serde::Deserialize)]
enum Step {
    Wait { first: i64 },
    Go { first: String, times: u8 },
}

fn main() {
    let texts = [
        r#""Clear""#,
        r#"{"Cull": 3}"#,
        r#"{"Scale": [1.5, -2]}"#,
        r#"{"Stencil": {"fail": -4, "faces": 2}}"#,
        r#"{"Enable": {"first": 1, "on": [true, false]}}"#,
        r#"{"Bind": {"first": 7, "buffers": [{"offset": 8, "size": null}, {"offset": 9, "size": 10}]}}"#,
        r#"{"Bind": [5, []]}"#,
        r#"{"Stencil": {"faces": 2}}"#,
        r#"{"Enable": {"first": 1, "first": 2}}"#,
        r#"{"Other": 1}"#,
        r#""Cull""#,
        r#"{"Scale": [1.5]}"#,
        "7",
    ];
    for text in texts {
        match serde_json::from_slice::<Record>(text.as_bytes()) {
            Ok(r) => println!("{r:?}"),
            Err(e) => println!("refused: {e}"),
        }
    }
    for text in [r#"{"Wait": {"first": -9}}"#, r#"{"Go": {"first": "x", "times": 3}}"#, r#"{"Go": {"first": "x", "times": 300}}"#] {
        match serde_json::from_slice::<Step>(text.as_bytes()) {
            Ok(r) => println!("{r:?}"),
            Err(e) => println!("refused: {e}"),
        }
    }
}
