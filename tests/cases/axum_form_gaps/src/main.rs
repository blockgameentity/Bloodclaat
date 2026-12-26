//! Forms whose refusals would name the field a value was wrong in, which is not kept: no route is built with one.
//! Nor is a value shown whose library alone knows what is in it.
//@ gaps-in: form_urlencoded percent-encoding serde serde_core serde_urlencoded itoa ryu
//@ gap: a `Form` of `axum_form_gaps::numbers::Age`, which is more than texts
//@ gap: a `Form` of `axum_form_gaps::own::Word`, which is more than texts
//@ gap: a `Form` of `axum_form_gaps::by::Loud`, which is more than texts
//@ gap: Debug of http::request::Parts

use axum::routing::post;
use axum::{Form, Router};

mod numbers {
    #[derive(serde::Deserialize)]
    pub struct Age {
        pub age: u8,
    }
}

mod own {
    use serde::{Deserialize, Deserializer};

    pub struct Word {
        pub word: String,
    }

    impl<'de> Deserialize<'de> for Word {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let all: Vec<(String, String)> = Deserialize::deserialize(deserializer)?;
            Ok(Word { word: format!("{all:?}") })
        }
    }
}

mod by {
    use serde::{Deserialize, Deserializer};

    #[derive(Deserialize)]
    pub struct Loud {
        #[serde(deserialize_with = "loud")]
        pub word: String,
    }

    fn loud<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
        Ok(String::deserialize(deserializer)?.to_uppercase())
    }
}

async fn aged(Form(form): Form<numbers::Age>) -> String {
    form.age.to_string()
}

async fn worded(Form(form): Form<own::Word>) -> String {
    form.word
}

async fn loud(Form(form): Form<by::Loud>) -> String {
    form.word
}

/// What `Debug` shows of the parts is what `http` keeps in them.
#[derive(Debug)]
struct Kept {
    parts: axum::http::request::Parts,
}

fn kept(parts: axum::http::request::Parts) -> usize {
    format!("{:?}", Kept { parts }).len()
}

fn one() -> Router {
    Router::new().route("/", post(aged))
}

fn two() -> Router {
    Router::new().route("/", post(worded))
}

fn three() -> Router {
    Router::new().route("/", post(loud))
}

fn main() {
    let _ = (one(), two(), three(), kept as fn(_) -> _);
    println!("built");
}
