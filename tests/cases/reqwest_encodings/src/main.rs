//! `reqwest` with all four encodings: what it asks for, each of them read, cut off, damaged and empty.

async fn show(client: &reqwest::Client, path: &str) {
    let base = std::env::var("BASE").unwrap_or_default();
    let res = match client.get(format!("{base}/{path}")).send().await {
        Ok(res) => res,
        Err(e) => return println!("{path}: not sent: {}", e.without_url()),
    };
    let headers = res.headers();
    let asked = headers.get("x-asked").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    print!("{path}: asked {asked}, encoding {:?}, length {:?} {:?}, ", headers.get("content-encoding"), headers.get("content-length"), res.content_length());
    match res.bytes().await {
        Ok(body) => println!("{:?}", &body[..]),
        Err(e) => println!("{e} {}", e.is_decode()),
    }
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let client = reqwest::Client::new();
    show(&client, "none").await;
    for encoding in ["gzip", "deflate", "br", "zstd"] {
        for fault in ["", "/cut", "/half", "/plain", "/empty", "/more", "/twice"] {
            show(&client, &format!("{encoding}{fault}")).await;
        }
    }
    show(&reqwest::Client::builder().no_zstd().no_deflate().build()?, "zstd").await;
    show(&reqwest::Client::builder().no_gzip().no_brotli().build()?, "br").await;
    show(&reqwest::Client::builder().no_gzip().no_brotli().no_zstd().deflate(false).build()?, "gzip").await;
    Ok(())
}
