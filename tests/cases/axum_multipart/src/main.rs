//! `axum::extract::Multipart`: asked for by a handler, and read by a trait of the program with a ceiling for
//! each part, as an upload route has it. Bodies that end early or are no multipart at all, and names in every form.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::multipart::{Field, MultipartError};
use axum::extract::{DefaultBodyLimit, FromRequest, Multipart, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;

/// Every part as it is said to be, up to the first error, which is the answer.
async fn list(mut parts: Multipart) -> Result<String, MultipartError> {
    let mut out = String::new();
    while let Some(field) = parts.next_field().await? {
        let name = field.name().map(str::to_string);
        let file = field.file_name().unwrap_or("-").to_string();
        let kind = field.content_type().map(str::to_string);
        let more = field.headers().get("x-more").is_some();
        let count = field.headers().len();
        let data = field.bytes().await?;
        out.push_str(&format!("[{name:?} {file} {kind:?} {more} {count} {}]", String::from_utf8_lossy(&data)));
    }
    Ok(out)
}

/// Looks at the parts, and never at what is in them.
async fn names(mut parts: Multipart) -> Response {
    let mut out = Vec::new();
    loop {
        match parts.next_field().await {
            Ok(Some(field)) => out.push(field.name().unwrap_or("?").to_string()),
            Ok(None) => return out.join(",").into_response(),
            Err(error) => return (StatusCode::IM_A_TEAPOT, format!("{} then {error}: {} {} {error:?}", out.join(","), error.status().as_u16(), error.body_text())).into_response(),
        }
    }
}

enum Refused {
    Unread(String),
    TooLarge(usize),
}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        match self {
            Refused::Unread(why) => (StatusCode::BAD_REQUEST, why).into_response(),
            Refused::TooLarge(limit) => (StatusCode::PAYLOAD_TOO_LARGE, format!("over {limit}")).into_response(),
        }
    }
}

trait Parts {
    async fn of(request: Request) -> Result<Multipart, Refused>;
}

impl Parts for Multipart {
    async fn of(request: Request) -> Result<Multipart, Refused> {
        Multipart::from_request(request, &()).await.map_err(|error| Refused::Unread(format!("no parts: {error}")))
    }
}

async fn read_part(field: &mut Field<'_>, limit: usize) -> Result<Vec<u8>, Refused> {
    let mut all: Vec<u8> = Vec::new();
    while let Some(chunk) = field.chunk().await.map_err(|error| Refused::Unread(format!("no part: {error}")))? {
        if all.len().saturating_add(chunk.len()) > limit {
            return Err(Refused::TooLarge(limit));
        }
        all.extend_from_slice(&chunk);
    }
    Ok(all)
}

async fn upload(request: Request) -> Result<String, Refused> {
    let mut parts = Multipart::of(request).await?;
    let mut note: Option<Vec<u8>> = None;
    let mut blob: Option<(String, Vec<u8>)> = None;
    let mut seen = 0usize;
    while let Some(mut field) = parts.next_field().await.map_err(|error| Refused::Unread(format!("no field: {error}")))? {
        let name = field.name().map(str::to_string);
        let kind = field.content_type().map(str::to_string);
        seen += match name.as_deref() {
            Some("note") => {
                let bytes = read_part(&mut field, 8).await?;
                let len = bytes.len();
                note = Some(bytes);
                len
            }
            Some("blob") => {
                let bytes = read_part(&mut field, 20).await?;
                let len = bytes.len();
                blob = Some((kind.unwrap_or_else(|| "none".to_string()), bytes));
                len
            }
            _ => read_part(&mut field, 20).await?.len(),
        };
    }
    let note = note.ok_or_else(|| Refused::Unread("no note".to_string()))?;
    Ok(format!("{} {:?} {seen}", note.len(), blob))
}

fn ask(address: &SocketAddr, path: &str, kind: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let kind = if kind.is_empty() { String::new() } else { format!("content-type: {kind}\r\n") };
    stream.write_all(format!("POST {path} HTTP/1.1\r\nhost: x\r\n{kind}connection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len()).as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    format!("{} | {body}", head.lines().next().unwrap_or("nothing"))
}

fn part(head: &str, data: &str) -> String {
    format!("--B\r\n{head}\r\n\r\n{data}\r\n")
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/list", post(list)).route("/names", post(names)).route("/upload", post(upload)).layer(DefaultBodyLimit::max(400));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let one = part("Content-Disposition: form-data; name=\"note\"", "hello");
    for kind in ["", "text/plain", "multipart/form-data", "multipart/mixed; boundary=B", "Multipart/Form-Data; Boundary=B", "multipart/form-data; boundary=\"B\"", "multipart/form-data; charset=UTF-8; boundary=B", "multipart/form-data; boundary=", "multipart/form-data;boundary=b", "multipart/form-data boundary=B", "multipart/form-data+x; boundary=B", "multipart/form-data; boundary=B; boundary=C"] {
        println!("{kind}: {}", ask(&address, "/list", kind, &format!("{one}--B--\r\n")));
    }

    let bodies = [
        String::new(),
        "--B--".to_string(),
        "--B".to_string(),
        "text before\r\n--B--".to_string(),
        "no boundary".to_string(),
        format!("{one}{}--B--", part("content-disposition: form-data; name=blob; filename=\"a b.png\"\r\nContent-Type: Image/PNG; Charset=UTF-8\r\nX-More: 1", "0123\r\n456--B")),
        format!("{one}{}--B--", part("Content-Disposition: form-data; filename=x.txt ; name = \"q\\\"uo;te\"\r\nContent-Type: nonsense", "")),
        format!("{one}{}--B--", part("Content-Disposition: form-data; filename=\"only\"", "é")),
        format!("{one}{}--B--", part("Content-Disposition: form-data; surname=x; name=", "b")),
        format!("{one}{}--B--", part("Content-Disposition: form-data; name=\"open", "b")),
        format!("{one}{}--B--", part("Content-Type: text/plain\r\nContent-Type: text/html", "c")),
        format!("{one}--B \t\r\nContent-Disposition: form-data; name=blob\r\n\r\n01234567890123456789\r\n--B--"),
        format!("{one}--B x\r\n\r\n\r\nd\r\n--B--"),
        format!("{one}--B\r\n\r\nd\r\n--B--"),
        format!("{one}--B\r\nbad header\r\n\r\nd\r\n--B--"),
        format!("{one}--Bx: 1\r\n\r\nd\r\n--B--"),
        format!("{one}--B\r\nContent-Disposition: form-data; name=\"cut\"\r\n\r\nno end"),
        format!("{one}--B\r\nContent-Disposition: form-data; name=\"cut\"\r\n\r\n"),
        format!("{one}--B\r\nContent-Disposition: form-data; name=\"cut\"\r\n"),
        format!("{one}--B\r\n\r\n\r\n\r\n--B-"),
        format!("{one}{}--B--", part("Content-Disposition: form-data; name=\"note\"", "nine char")),
        format!("{one}{}--B--", part("Content-Disposition: form-data; name=\"other\"", "more than the twenty of a part")),
        format!("{one}{}--B--", part("Content-Disposition: form-data; name=\"long\"", &"x".repeat(400))),
    ];
    for (i, body) in bodies.iter().enumerate() {
        for path in ["/list", "/names", "/upload"] {
            println!("{i} {path}: {}", ask(&address, path, "multipart/form-data; boundary=B", body));
        }
    }
}
