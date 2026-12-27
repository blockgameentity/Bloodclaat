//! A map of headers whose values are the program's own checked text, over an older `http`, and what turns it into
//! the maps of either version. One generic type is over such a map with its argument written and left out.
use std::fmt;

#[derive(Debug, Clone)]
struct Text {
    of: Inner,
}

#[derive(Debug, Clone)]
enum Inner {
    Old(older::HeaderValue),
    New(http::HeaderValue),
}

impl Text {
    fn from_old(value: older::HeaderValue) -> Result<Self, std::str::Utf8Error> {
        std::str::from_utf8(value.as_bytes())?;
        Ok(Text { of: Inner::Old(value) })
    }

    fn from_new(value: http::HeaderValue) -> Result<Self, std::str::Utf8Error> {
        std::str::from_utf8(value.as_bytes())?;
        Ok(Text { of: Inner::New(value) })
    }

    fn into_new(self) -> http::HeaderValue {
        match self.of {
            Inner::New(v) => v,
            Inner::Old(v) => http::HeaderValue::from_bytes(v.as_bytes()).expect("a value of either"),
        }
    }
}

impl AsRef<str> for Text {
    fn as_ref(&self) -> &str {
        let bytes = match &self.of {
            Inner::Old(v) => v.as_bytes(),
            Inner::New(v) => v.as_bytes(),
        };
        std::str::from_utf8(bytes).expect("only text is kept")
    }
}

impl From<Text> for String {
    fn from(value: Text) -> Self {
        value.as_ref().to_string()
    }
}

#[derive(Clone, Default)]
struct Headers {
    headers: older::HeaderMap<Text>,
}

impl fmt::Debug for Headers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut map = f.debug_map();
        for (key, value) in self.headers.iter() {
            map.entry(&key.as_str(), &value.as_ref());
        }
        map.finish()
    }
}

struct HeadersIter<'a> {
    inner: older::header::Iter<'a, Text>,
}

impl<'a> Iterator for HeadersIter<'a> {
    type Item = (&'a str, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|(k, v)| (k.as_str(), v.as_ref()))
    }
}

impl<'a> IntoIterator for &'a Headers {
    type Item = (&'a str, &'a str);
    type IntoIter = HeadersIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        HeadersIter { inner: self.headers.iter() }
    }
}

impl Headers {
    fn new() -> Self {
        Self::default()
    }

    fn get(&self, key: impl AsRef<str>) -> Option<&str> {
        self.headers.get(key.as_ref()).map(|v| v.as_ref())
    }

    fn get_all(&self, key: &str) -> impl Iterator<Item = &str> {
        self.headers.get_all(key).iter().map(|v| v.as_ref())
    }

    fn insert(&mut self, key: &'static str, value: &'static str) -> Option<String> {
        let key = older::HeaderName::from_static(key);
        let value = Text::from_old(older::HeaderValue::from_static(value)).unwrap();
        self.headers.insert(key, value).map(|old| old.into())
    }

    fn append(&mut self, key: &'static str, value: &'static str) -> bool {
        let value = Text::from_old(older::HeaderValue::from_static(value)).unwrap();
        self.headers.append(older::HeaderName::from_static(key), value)
    }

    fn remove(&mut self, key: &str) -> Option<String> {
        self.headers.remove(key).map(|v| v.as_ref().to_string())
    }

    fn into_new(self) -> http::HeaderMap {
        let mut headers = http::HeaderMap::new();
        headers.reserve(self.headers.len());
        headers.extend(self.headers.into_iter().map(|(k, v)| {
            (k.map(|n| http::HeaderName::from_bytes(n.as_str().as_bytes()).expect("a name of either")), v.into_new())
        }));
        headers
    }
}

impl TryFrom<http::HeaderMap> for Headers {
    type Error = String;

    fn try_from(value: http::HeaderMap) -> Result<Self, Self::Error> {
        if let Some(bad) = value.iter().find_map(|(k, v)| std::str::from_utf8(v.as_bytes()).err().map(|e| format!("{k}: {e}"))) {
            return Err(bad);
        }
        let mut headers: older::HeaderMap<Text> = Default::default();
        headers.extend(value.into_iter().map(|(k, v)| {
            (k.map(|n| older::HeaderName::from_bytes(n.as_str().as_bytes()).expect("known")), Text::from_new(v).expect("checked above"))
        }));
        Ok(Headers { headers })
    }
}

struct Slot<T> {
    held: Vec<T>,
}

impl<T> Slot<T> {
    fn new() -> Self {
        Slot { held: Vec::new() }
    }

    fn send(&mut self, value: T) -> usize {
        self.held.push(value);
        self.held.len()
    }

    fn take(&mut self) -> Option<T> {
        self.held.pop()
    }
}

struct Incoming {
    trailers: Slot<http::HeaderMap>,
}

fn incoming() -> Incoming {
    let trailers = Slot::new();
    Incoming { trailers }
}

fn main() {
    let mut h = Headers::new();
    println!("{:?} {}", h.insert("b", "1"), h.append("a", "2"));
    println!("{} {}", h.append("b", "3"), h.append("c", "4"));
    println!("{h:?} {} {}", h.headers.len(), h.headers.keys_len());
    println!("{:?} {:?} {:?}", h.get("B"), h.get(String::from("a")), h.get("none"));
    println!("{:?}", h.get_all("b").collect::<Vec<_>>());
    for (name, value) in &h {
        println!("{name}: {value}");
    }
    let mut steps = h.into_iter_twice();
    println!("{:?} {:?}", steps.next(), steps.count());

    let new = h.clone().into_new();
    println!("{new:?}");
    let mut back = Headers::try_from(new.clone()).unwrap();
    println!("{:?} {:?}", back.insert("b", "5"), back);
    back.append("b", "6");
    println!("{:?} {:?}", back.remove("b"), back);
    println!("{:?} {}", back.remove("b"), back.headers.contains_key("c"));

    let mut other = new.clone();
    other.append("d", http::HeaderValue::from_static("7"));
    let mut had = http::HeaderMap::new();
    had.insert("b", http::HeaderValue::from_static("gone"));
    had.insert("z", http::HeaderValue::from_static("kept"));
    had.extend(other);
    had.extend([(http::header::HOST, http::HeaderValue::from_static("x")), (http::header::HOST, http::HeaderValue::from_static("y"))]);
    println!("{had:?}");

    let mut bytes = http::HeaderMap::new();
    bytes.insert("e", http::HeaderValue::from_bytes(b"\xff").unwrap());
    println!("{:?}", Headers::try_from(bytes).map(|h| h.headers.len()));

    let mut slot = incoming();
    println!("{} {}", slot.trailers.send(new.clone()), slot.trailers.send(http::HeaderMap::new()));
    println!("{:?} {:?} {:?}", slot.trailers.take(), slot.trailers.take(), slot.trailers.take());
}

impl Headers {
    fn into_iter_twice(&self) -> HeadersIter<'_> {
        self.into_iter()
    }
}
