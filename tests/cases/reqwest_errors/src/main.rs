//! What `to_string` of a `reqwest::Error` says: of a refused connection, a status the server gives
//! its own words to, a body that is no JSON and a server that does not answer in time.
//@ gaps-in: memchr serde serde_core serde_json

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use serde::Deserialize;

#[derive(Deserialize)]
struct Answer {
    a: u32,
}

fn answer(listener: TcpListener) {
    let mut silent = Vec::new();
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { return };
        let mut head = [0u8; 4096];
        let read = stream.read(&mut head).unwrap_or(0);
        let asked = String::from_utf8_lossy(&head[..read]).into_owned();
        let (status, body) = match asked.split([' ', '?']).nth(1).unwrap_or("") {
            "/missing" => ("404 Not Found", ""),
            "/named" => ("503 Gone \"fishing\"\tin \\ peace", ""),
            "/unnamed" => ("499", ""),
            "/foreign" => ("502 Caf\u{e9}", ""),
            "/broken" => ("200 OK", "{\"a\": "),
            "/good" => ("200 OK", "{\"a\": 1}"),
            _ => {
                silent.push(stream);
                continue;
            }
        };
        let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
    }
}

async fn fetch(client: &reqwest::Client, url: String) -> Result<String, String> {
    let response = client.get(url).timeout(Duration::from_millis(500)).send().await.map_err(|e| e.to_string())?;
    let response = response.error_for_status().map_err(|e| e.to_string())?;
    let answer = response.json::<Answer>().await.map_err(|e| e.to_string())?;
    Ok(format!("a = {}", answer.a))
}

fn port_of(address: &SocketAddr) -> String {
    format!(":{}/", address.port())
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || answer(listener));
    let refused = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();

    let client = reqwest::Client::default();
    for path in ["/good", "/missing", "/named", "/foreign", "/unnamed", "/broken", "/silent"] {
        match fetch(&client, format!("http://{address}{path}?q=1")).await {
            Ok(value) => println!("{path}: {value}"),
            Err(text) => println!("{path}: {}", text.replace(&port_of(&address), ":PORT/")),
        }
    }
    match fetch(&client, format!("http://{refused}")).await {
        Ok(value) => println!("refused: {value}"),
        Err(text) => println!("refused: {}", text.replace(&port_of(&refused), ":PORT/")),
    }
}
