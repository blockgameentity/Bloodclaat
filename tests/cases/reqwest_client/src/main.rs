//! `reqwest`'s client: methods, headers, bodies, status, redirects, a timeout and the errors.

use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let base = std::env::var("BASE").unwrap_or_default();
    let client = reqwest::Client::builder().user_agent("case/1").timeout(Duration::from_secs(10)).build()?;
    let res = client.get(format!("{base}/hello")).header("x-one", "1").send().await?;
    println!("{} {}", res.status(), res.status().is_success());
    println!("{}", res.text().await?);

    let res = client.post(format!("{base}/echo")).bearer_auth("t0k").body("a=1").send().await?;
    println!("{} {}", res.status().as_u16(), res.text().await?);
    let text = client.put(format!("{base}/echo")).header("content-type", "text/plain").body(String::from("b")).send().await?.text().await?;
    println!("{text}");
    println!("{}", client.delete(format!("{base}/echo")).send().await?.text().await?);
    println!("{}", client.post(format!("{base}/echo")).send().await?.text().await?);
    println!("{}", client.head(format!("{base}/echo")).send().await?.status());

    let got = client.get(format!("{base}/latin")).send().await?.bytes().await?;
    println!("{} {:?}", got.len(), &got[..]);
    let mut res = client.get(format!("{base}/hello")).send().await?;
    let mut all = Vec::new();
    while let Some(chunk) = res.chunk().await? {
        all.extend_from_slice(&chunk);
    }
    println!("{} {:?} [{}]", String::from_utf8_lossy(&all), res.content_length(), res.text().await?);

    let owned = vec![(String::from("q"), String::from("a b&c=ü/*")), (String::from("n"), String::from("-._~"))];
    println!("{}", client.get(format!("{base}/find")).query(&[("x", "1")]).query(&owned).basic_auth("u", Some("p:w")).send().await?.text().await?);
    println!("{}", client.post(format!("{base}/form?k=v")).form(&[("name", "a value"), ("e", "")]).query(&[("z", "+")]).basic_auth("user", None::<&str>).send().await?.text().await?);

    for path in ["/see-other", "/moved"] {

        println!("{}", client.post(format!("{base}{path}")).body("kept?").send().await?.text().await?);
    }
    println!("{}", client.get(format!("{base}/latin")).send().await?.text().await?);

    for path in ["/missing", "/broken"] {
        let res = client.get(format!("{base}{path}")).send().await?;
        println!("{}", res.status());
        if let Err(e) = res.error_for_status() {
            println!("{} {}", e.is_status(), e.status().map(|s| s.as_u16()).unwrap_or(0));
            println!("{}", e.without_url());
        }
    }

    match client.get(format!("{base}/loop")).send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {}", e.is_redirect(), e.without_url()),
    }
    match client.get(format!("{base}/slow")).timeout(Duration::from_millis(200)).send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {}", e.is_timeout(), e.without_url()),
    }
    match reqwest::Client::new().get("http://127.0.0.1:1/x").send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {} {e}", e.is_timeout(), e.is_connect()),
    }
    // A user and password of a URL are in no error's text.
    match client.get("http://u:secret@127.0.0.1:1/p?q=1").send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{e}"),
    }
    println!("{}", client.get(format!("{}/auth", base.replace("//", "//u:secret@"))).send().await?.text().await?);
    match client.get("no url").send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {e}", e.is_builder()),
    }
    match client.get(format!("{base}/x")).header("x-two", "a\r\nx-three: 3").send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{}", e.is_builder()),
    }

    let still = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(5)).build()?;
    println!("{}", still.get(format!("{base}/see-other")).send().await?.status());
    let once = reqwest::Client::builder().redirect(reqwest::redirect::Policy::limited(1)).build()?;
    match once.get(format!("{base}/loop")).send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {}", e.is_redirect(), e.without_url()),
    }
    let secure = reqwest::Client::builder().https_only(true).build()?;
    match secure.get(format!("{base}/x")).send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {}", e.is_builder(), e.without_url()),
    }

    // `http`'s types, both ways.
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("x-many", reqwest::header::HeaderValue::from_static("1"));
    headers.append("x-many", reqwest::header::HeaderValue::from_static("2"));
    let res = client
        .request(reqwest::Method::PATCH, format!("{base}/echo"))
        .header("x-many", "0")
        .headers(headers)
        .header(reqwest::header::ACCEPT, reqwest::header::HeaderValue::from_static("text/plain"))
        .send()
        .await?;
    println!("{}", res.status() == reqwest::StatusCode::OK);
    println!("{}", res.headers().contains_key(reqwest::header::CONTENT_LENGTH));
    println!("{}", res.text().await?);
    let res = client.get(format!("{base}/see-other")).send().await?;
    println!("{:?}", res.headers().get("content-length").map(|v| v.len()));

    // TLS: a server with a certificate of its own, and one that asks the client for one too.
    let port = client.get(format!("{base}/tls-port")).send().await?.text().await?;
    let secret = format!("https://127.0.0.1:{port}/page");
    let pem = client.get(format!("{base}/cert")).send().await?.bytes().await?;
    match reqwest::Client::new().get(&secret).send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{} {}", e.is_connect(), e.is_request()),
    }
    let trusting = reqwest::Client::builder().add_root_certificate(reqwest::Certificate::from_pem(&pem)?).build()?;
    println!("{}", trusting.get(&secret).send().await?.text().await?);
    let only = reqwest::Client::builder().tls_certs_only(vec![reqwest::Certificate::from_pem(&pem)?]).build()?;
    println!("{}", only.get(&secret).send().await?.text().await?);
    let unchecked = reqwest::Client::builder().danger_accept_invalid_certs(true).build()?;
    println!("{}", unchecked.get(&secret).send().await?.text().await?);
    let port = client.get(format!("{base}/mutual-port")).send().await?.text().await?;
    let mutual = format!("https://127.0.0.1:{port}/page");
    match trusting.get(&mutual).send().await {
        Ok(_) => println!("?"),
        Err(e) => println!("{}", e.is_request()),
    }
    let identity = client.get(format!("{base}/identity")).send().await?.bytes().await?;
    let shown = reqwest::Client::builder()
        .add_root_certificate(reqwest::Certificate::from_pem(&pem)?)
        .identity(reqwest::Identity::from_pem(&identity)?)
        .build()?;
    println!("{}", shown.get(&mutual).send().await?.text().await?);

    // Thirty-two tasks
    // Thirty-two tasks on one client.
    let mut tasks = Vec::new();
    for i in 0..32 {
        let client = client.clone();
        let url = format!("{base}/n{i}");
        tasks.push(tokio::spawn(async move { client.get(url).send().await?.text().await }));
    }
    for task in tasks {
        println!("{}", task.await.unwrap()?);
    }
    Ok(())
}
