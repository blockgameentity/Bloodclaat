//! `serde_urlencoded::from_str` into structs, as a query string is read: text the struct owns, numbers, choices,
//! what may be left out, and what is refused.
//@ gaps-in: form_urlencoded percent-encoding serde serde_core serde_urlencoded itoa ryu

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Order {
    Newest,
    OldestFirst,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    limit: Option<u32>,
    offset: Option<i64>,
    #[serde(default)]
    with_closed: bool,
    search: Option<String>,
    order: Option<Order>,
}

#[derive(Debug, Deserialize)]
struct One {
    name: String,
    share: f64,
}

fn main() {
    for query in [
        "",
        "limit=20&offset=-5",
        "limit=20&limit=30",
        "limit=",
        "limit=abc",
        "limit=-1",
        "search=a+b%20c%C3%A6&withClosed=true",
        "search=%FF&&other=1",
        "search",
        "order=oldest_first&withClosed=1",
        "order=oldest_first",
        "order=none",
        "&=&limit=4294967296",
    ] {
        match serde_urlencoded::from_str::<Page>(query) {
            Ok(page) => println!("{query}: {page:?}"),
            Err(error) => println!("{query}: refused, {error}"),
        }
    }
    for query in ["name=x&share=0.5", "share=1", "name=%", "name=%4&share=2e3"] {
        match serde_urlencoded::from_str::<One>(query) {
            Ok(one) => println!("{query}: {} {}", one.name, one.share),
            Err(error) => println!("{query}: refused, {error}"),
        }
    }
}
