// Fields of the alias's type, one written with the default itself left out.
use wire::{Body, HttpResponse, Kept, Response};

#[derive(Debug)]
struct ErrorResponse {
    raw: HttpResponse,
}

#[derive(Debug)]
enum Failure {
    Answered(ErrorResponse),
    Unread { raw: Response, tries: u32 },
    Text(Response<String>),
}

fn status(f: &Failure) -> u16 {
    match f {
        Failure::Answered(e) => e.raw.status,
        Failure::Unread { raw, tries } => raw.status + *tries as u16,
        Failure::Text(r) => r.status,
    }
}

fn main() {
    let all = [
        Failure::Answered(ErrorResponse { raw: Response::new(500, Body(vec![1, 2])) }),
        Failure::Unread { raw: Response::new(404, Body(vec![])), tries: 3 },
        Failure::Text(Response::new(200, "fine".to_string())),
    ];
    for f in &all {
        println!("{} {:?}", status(f), f);
    }
    let kept = Kept { last: Some(Response::new(201, Body(vec![7]))) };
    println!("{:?} {}", kept, kept.last.as_ref().map(|r| r.body.0.len()).unwrap_or(0));
}
