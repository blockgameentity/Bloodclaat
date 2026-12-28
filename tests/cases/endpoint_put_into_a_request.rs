//! A request changed in place by what an endpoint says: its address, then each header with all its values, as
//! `apply_http_endpoint` of the AWS SDK.
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug)]
struct SerdeError {
    message: String,
}

impl SerdeError {
    fn custom(message: impl Into<String>) -> Self {
        SerdeError { message: message.into() }
    }
}

#[derive(Debug)]
enum HttpError {
    Empty,
    Bad(String),
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HttpError::Empty => f.write_str("nothing there"),
            HttpError::Bad(what) => write!(f, "bad: {what}"),
        }
    }
}

#[derive(Debug)]
struct Uri {
    text: String,
}

impl Uri {
    fn set_endpoint(&mut self, endpoint: &str) -> Result<(), HttpError> {
        if endpoint.is_empty() {
            return Err(HttpError::Empty);
        }
        if endpoint.contains(' ') {
            return Err(HttpError::Bad(endpoint.to_string()));
        }
        self.text = format!("{endpoint}{}", self.text);
        Ok(())
    }
}

#[derive(Debug, Default)]
struct Headers {
    all: Vec<(String, String)>,
}

impl Headers {
    fn remove(&mut self, name: &str) -> Option<String> {
        let at = self.all.iter().position(|(n, _)| n == name)?;
        Some(self.all.remove(at).1)
    }
    fn append(&mut self, name: impl Into<String>, value: impl Into<String>) -> bool {
        self.all.push((name.into(), value.into()));
        true
    }
}

#[derive(Debug)]
struct Request<B> {
    body: B,
    uri: Uri,
    headers: Headers,
}

impl<B> Request<B> {
    fn uri_mut(&mut self) -> &mut Uri {
        &mut self.uri
    }
    fn headers_mut(&mut self) -> &mut Headers {
        &mut self.headers
    }
}

struct Endpoint {
    url: Cow<'static, str>,
    headers: HashMap<Cow<'static, str>, Vec<Cow<'static, str>>>,
}

impl Endpoint {
    fn url(&self) -> &str {
        &self.url
    }
    fn headers(&self) -> impl Iterator<Item = (&str, impl Iterator<Item = &str>)> {
        self.headers.iter().map(|(k, v)| (k.as_ref(), v.iter().map(|v| v.as_ref())))
    }
}

fn apply(request: &mut Request<String>, endpoint: &Endpoint, prefix: Option<&str>) -> Result<(), SerdeError> {
    let endpoint_url = match prefix {
        None => Cow::Borrowed(endpoint.url()),
        Some(prefix) => Cow::Owned(format!("{prefix}{}", endpoint.url())),
    };
    request.uri_mut().set_endpoint(&endpoint_url).map_err(|e| SerdeError::custom(format!("failed to apply `{endpoint_url}`: {e}")))?;
    for (header_name, header_values) in endpoint.headers() {
        request.headers_mut().remove(header_name);
        for value in header_values {
            request.headers_mut().append(header_name.to_owned(), value.to_owned());
        }
    }
    Ok(())
}

fn main() {
    for (url, prefix) in [("host", None), ("host", Some("a.")), ("", None), ("two words", None)] {
        let mut headers = HashMap::new();
        headers.insert(Cow::Borrowed("x-one"), vec![Cow::Borrowed("1"), Cow::Owned("2".to_string())]);
        let endpoint = Endpoint { url: Cow::Borrowed(url), headers };
        let mut request = Request { body: "b".to_string(), uri: Uri { text: "/p".to_string() }, headers: Headers::default() };
        request.headers.append("x-one", "old");
        println!("{:?}", apply(&mut request, &endpoint, prefix));
        println!("{} {:?} {:?}", request.body, request.uri, request.headers);
    }
}
