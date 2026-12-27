//@ gaps-in: tokio-stream
//@ gaps-in: futures-core
//@ gaps-in: pin-project-lite
// A channel read as a stream: tokio-stream's wrappers of both receivers, and one of the program's that changes each item.
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::wrappers::{ReceiverStream, UnboundedReceiverStream};
use tokio_stream::{Stream, StreamExt};

struct Named {
    from: mpsc::Receiver<u32>,
    seen: u32,
}

impl Stream for Named {
    type Item = String;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<String>> {
        match self.from.poll_recv(cx) {
            Poll::Ready(Some(n)) => {
                self.seen += 1;
                Poll::Ready(Some(format!("{n} as number {}", self.seen)))
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

#[derive(Debug)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("end {}", self.0);
    }
}

#[tokio::main]
async fn main() {
    // The sender waits for room, the reader for what comes.
    let (tx, rx) = mpsc::channel::<String>(1);
    let sent = tokio::spawn(async move {
        for n in 0..4 {
            tokio::time::sleep(Duration::from_millis(5)).await;
            tx.send(format!("item {n}")).await.unwrap();
        }
    });
    let mut stream = ReceiverStream::new(rx);
    while let Some(item) = stream.next().await {
        println!("{item}");
    }
    sent.await.unwrap();
    println!("after the end: {:?}", stream.next().await);

    let (tx, rx) = mpsc::unbounded_channel::<Loud>();
    tx.send(Loud("first")).unwrap();
    tx.send(Loud("second")).unwrap();
    tx.send(Loud("never read")).unwrap();
    let mut stream = UnboundedReceiverStream::new(rx);
    for _ in 0..2 {
        if let Some(one) = stream.next().await {
            println!("got {}", one.0);
        }
    }
    drop(stream);
    println!("dropped");
    drop(tx);

    let (tx, rx) = mpsc::channel(4);
    let mut named = Named { from: rx, seen: 0 };
    tokio::spawn(async move {
        for n in [7, 8, 9] {
            tx.send(n).await.unwrap();
        }
    });
    while let Some(text) = named.next().await {
        println!("{text}");
    }
}
