//@ gaps-in: futures-util
//@ gaps-in: futures-core
//@ gaps-in: futures-task
//@ gaps-in: slab
// Streams of `futures_util` kept as `Pin<Box<dyn Stream>>`, read one item at a time.
use futures_util::stream::{self, Stream, StreamExt};
use std::pin::Pin;

type Chunks = Pin<Box<dyn Stream<Item = Result<String, std::io::Error>> + Send>>;

fn one(text: &str) -> Chunks {
    let text = text.to_string();
    Box::pin(stream::once(async move { Ok(text) }))
}

fn split(text: &str) -> Chunks {
    let body = text.to_string();
    Box::pin(stream::unfold(Some((body, 0usize)), move |state| async move {
        let (body, at) = state?;
        if at >= body.len() {
            return None;
        }
        tokio::task::yield_now().await;
        let end = (at + 3).min(body.len());
        let part = body[at..end].to_string();
        if part == "bad" {
            return Some((Err(std::io::Error::other("bad part")), None));
        }
        Some((Ok(part), Some((body, end))))
    }))
}

async fn read(mut from: Chunks) -> String {
    let mut out = String::new();
    while let Some(part) = from.next().await {
        match part {
            Ok(s) => {
                out.push_str(&s);
                out.push('|');
            }
            Err(e) => {
                out.push_str(&format!("({e})"));
            }
        }
    }
    out
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("{}", read(one("whole")).await);
    println!("{}", read(split("abcdefgh")).await);
    println!("{}", read(split("abcbadxyz")).await);
    println!("{}", read(split("")).await);
    let mut n = stream::iter(vec![1, 2, 3]).chain(stream::iter(vec![9]));
    let mut sum = 0;
    while let Some(x) = n.next().await {
        sum = sum * 10 + x;
    }
    println!("{sum}");
}
