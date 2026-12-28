//! Bytes lent to a trait's method and kept in the writer for longer than their loan says, by `transmute`, as the HTTP binding
//! serializer of the AWS SDK does with a payload it does not want to copy.
trait Shapes {
    fn write_string(&mut self, name: &str, value: &str) -> Result<(), String>;
    fn write_blob(&mut self, name: &str, value: &[u8]) -> Result<(), String>;
}

struct Text {
    out: String,
}

impl Shapes for Text {
    fn write_string(&mut self, name: &str, value: &str) -> Result<(), String> {
        self.out.push_str(&format!("{name}={value};"));
        Ok(())
    }
    fn write_blob(&mut self, name: &str, value: &[u8]) -> Result<(), String> {
        self.out.push_str(&format!("{name}={value:?};"));
        Ok(())
    }
}

struct Binder<'a, 'h, S> {
    body: S,
    headers: &'h mut Vec<String>,
    payload: Option<&'a [u8]>,
}

impl<'a, 'h, S: Shapes> Shapes for Binder<'a, 'h, S> {
    fn write_string(&mut self, name: &str, value: &str) -> Result<(), String> {
        if name == "payload" {
            // The value outlives the binder.
            self.payload = Some(unsafe { std::mem::transmute::<&[u8], &'a [u8]>(value.as_bytes()) });
            return Ok(());
        }
        if name.starts_with("x-") {
            self.headers.push(format!("{name}: {value}"));
            return Ok(());
        }
        self.body.write_string(name, value)
    }
    fn write_blob(&mut self, name: &str, value: &[u8]) -> Result<(), String> {
        if name == "payload" {
            self.payload = Some(unsafe { std::mem::transmute::<&[u8], &'a [u8]>(value) });
            return Ok(());
        }
        self.body.write_blob(name, value)
    }
}

struct Input {
    name: String,
    text: Option<String>,
    blob: Option<Vec<u8>>,
}

fn members(of: &Input, to: &mut dyn Shapes) -> Result<(), String> {
    to.write_string("x-name", &of.name)?;
    to.write_string("name", &of.name)?;
    if let Some(text) = &of.text {
        to.write_string("payload", text)?;
    }
    if let Some(blob) = &of.blob {
        to.write_blob("payload", blob)?;
    }
    Ok(())
}

fn request(of: &Input, headers: &mut Vec<String>) -> Result<Vec<u8>, String> {
    let (payload, body) = {
        let mut binder = Binder { body: Text { out: String::new() }, headers, payload: None };
        members(of, &mut binder)?;
        let payload = binder.payload;
        let body = if payload.is_some() { Vec::new() } else { binder.body.out.into_bytes() };
        (payload, body)
    };
    headers.push(format!("own {}", payload.is_some()));
    Ok(if let Some(payload) = payload { payload.to_vec() } else { body })
}

fn main() {
    for (text, blob) in [(None, None), (Some("hello there, a text longer than a word"), None), (None, Some(vec![1, 2, 250]))] {
        let input = Input { name: "n".to_string(), text: text.map(|t: &str| t.to_string()), blob };
        let mut headers = vec![];
        let sent = request(&input, &mut headers);
        println!("{sent:?}");
        println!("{headers:?}");
    }
}
