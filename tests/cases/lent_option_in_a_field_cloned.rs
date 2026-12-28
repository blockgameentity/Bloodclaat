//! `Option<&T>` in a field of a struct, cloned into a value of its own: `cx.peer_certificates.cloned().unwrap_or_default()` of rustls.
#[derive(Clone, Debug, Default, PartialEq)]
struct Chain(Vec<Vec<u8>>);

struct Quic {
    params: Option<Vec<u8>>,
}

struct Context<'a> {
    peer: Option<&'a Chain>,
    quic: &'a Quic,
    turns: u32,
}

#[derive(Debug)]
struct Kept {
    chain: Chain,
    params: Vec<u8>,
}

fn keep(cx: &mut Context<'_>) -> Kept {
    cx.turns += 1;
    let mut kept = Kept { chain: cx.peer.cloned().unwrap_or_default(), params: Vec::new() };
    if let Some(params) = &cx.quic.params {
        kept.params = params.to_vec();
    }
    kept
}

fn asked(cx: &Context<'_>) -> Option<Chain> {
    cx.peer.cloned()
}

fn main() {
    let chain = Chain(vec![vec![1, 2], vec![3]]);
    let quic = Quic { params: Some(vec![7]) };
    let none = Quic { params: None };
    let mut full = Context { peer: Some(&chain), quic: &quic, turns: 0 };
    let mut kept = keep(&mut full);
    kept.chain.0.push(vec![4]);
    println!("{kept:?} {:?} {}", asked(&full), full.turns);
    let mut empty = Context { peer: None, quic: &none, turns: 5 };
    println!("{:?} {:?} {} {}", keep(&mut empty), asked(&empty), empty.turns, chain.0.len());
}
