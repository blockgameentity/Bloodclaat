//! `reqwest` with the feature `gzip` alone: it asks for gzip and reads it whether it asked or not, and
//! leaves every other encoding as it came.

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
    let base = std::env::var("BASE").unwrap_or_default();
    let client = reqwest::Client::new();
    for path in ["none", "gzip", "GZIP", "br", "deflate", "zstd", "odd", "gzip/cut", "gzip/half", "gzip/sum", "gzip/plain", "gzip/empty", "gzip/more", "gzip/twice"] {
        show(&client, path).await;
    }
    for off in [reqwest::Client::builder().no_gzip().build()?, reqwest::Client::builder().gzip(false).build()?] {
        show(&off, "gzip").await;
    }
    show(&reqwest::Client::builder().no_gzip().gzip(true).no_brotli().build()?, "gzip").await;

    // A request that says what it takes keeps its own words, and the answer is read all the same.
    let res = client.get(format!("{base}/gzip")).header("Accept-Encoding", "identity").send().await?;
    println!("{:?}", res.headers().get("x-asked"));
    println!("{}", res.text().await?);
    let res = client.head(format!("{base}/gzip")).send().await?;
    println!("{:?}", res.headers().get("content-encoding"));
    println!("{:?}", res.text().await?);
    let text = client.get(format!("{base}/gzip/cut")).send().await?.text().await;
    println!("{:?}", text.map_err(|e| e.without_url().to_string()));
    let mut res = client.get(format!("{base}/gzip")).send().await?;
    while let Some(chunk) = res.chunk().await? {
        println!("{:?}", &chunk[..]);
    }
    Ok(())
}
