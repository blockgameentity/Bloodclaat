//! What a serializer writes into and gives back at its end, for a struct that holds a `&mut` in an `Option`
//! and puts back what it took when it is dropped, as url's `UrlQuery` in form_urlencoded's `Serializer`.
//@ gap: kept as a value, which would be a copy
//@ gap: taken out of its place
//@ gap: held in a local
//@ gap: answered back through a trait
pub trait Target {
    type Finished;
    fn as_mut_string(&mut self) -> &mut String;
    fn finish(self) -> Self::Finished;
}

impl Target for String {
    type Finished = Self;
    fn as_mut_string(&mut self) -> &mut String {
        self
    }
    fn finish(self) -> Self {
        self
    }
}

pub struct Serializer<T: Target> {
    target: Option<T>,
    start_position: usize,
}

impl<T: Target> Serializer<T> {
    pub fn for_suffix(mut target: T, start_position: usize) -> Self {
        if target.as_mut_string().len() < start_position {
            panic!("invalid length");
        }
        Serializer { target: Some(target), start_position }
    }
    pub fn append_pair(&mut self, name: &str, value: &str) -> &mut Self {
        let string = self.target.as_mut().expect("finished double").as_mut_string();
        if string.len() > self.start_position {
            string.push('&');
        }
        string.push_str(name);
        string.push('=');
        string.push_str(value);
        self
    }
    pub fn finish(&mut self) -> T::Finished {
        self.target.take().expect("finished double").finish()
    }
}

pub struct Url {
    text: String,
}

impl Url {
    fn take_fragment(&mut self) -> Option<String> {
        let at = self.text.find('#')?;
        let fragment = self.text[at + 1..].to_string();
        self.text.truncate(at);
        Some(fragment)
    }
    fn restore_fragment(&mut self, fragment: Option<String>) {
        if let Some(fragment) = fragment {
            self.text.push('#');
            self.text.push_str(&fragment);
        }
    }
    pub fn query_pairs_mut(&mut self) -> Serializer<UrlQuery<'_>> {
        let fragment = self.take_fragment();
        self.text.push('?');
        let start = self.text.len();
        Serializer::for_suffix(UrlQuery { url: Some(self), fragment }, start)
    }
}

pub struct UrlQuery<'a> {
    url: Option<&'a mut Url>,
    fragment: Option<String>,
}

impl<'a> Target for UrlQuery<'a> {
    type Finished = &'a mut Url;
    fn as_mut_string(&mut self) -> &mut String {
        &mut self.url.as_mut().unwrap().text
    }
    fn finish(mut self) -> &'a mut Url {
        let url = self.url.take().unwrap();
        url.restore_fragment(self.fragment.take());
        url
    }
}

impl Drop for UrlQuery<'_> {
    fn drop(&mut self) {
        if let Some(url) = self.url.take() {
            url.restore_fragment(self.fragment.take());
        }
    }
}

fn main() {
    let mut url = Url { text: "http://a#top".to_string() };
    url.query_pairs_mut().append_pair("b", "c").append_pair("d", "e");
    println!("{}", url.text);
    let mut other = Url { text: "http://b#end".to_string() };
    println!("{}", other.query_pairs_mut().append_pair("x", "y").finish().text);
    println!("{}", other.text);
    println!("{}", Serializer::for_suffix(String::new(), 0).append_pair("k", "v").finish());
}
