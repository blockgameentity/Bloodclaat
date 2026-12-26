//! A trait method that takes a callback as `&dyn Fn` or `&mut dyn FnMut` over a `dyn` of a trait, as serializers do.
#[derive(Debug, PartialEq)]
pub struct Fault(String);

pub struct Schema {
    name: String,
}

pub trait Serializer {
    fn write_list(&mut self, schema: &Schema, elements: &dyn Fn(&mut dyn Serializer) -> Result<(), Fault>) -> Result<(), Fault>;
    fn write_text(&mut self, text: &str) -> Result<(), Fault>;
}

pub trait Deserializer {
    fn read_all(&mut self, schema: &Schema, consumer: &mut dyn FnMut(&Schema, &mut dyn Deserializer) -> Result<(), Fault>) -> Result<(), Fault>;
    fn read_number(&mut self) -> Result<u32, Fault>;
}

#[derive(Default)]
pub struct Collector {
    found: Vec<String>,
}

impl Serializer for Collector {
    fn write_list(&mut self, _: &Schema, elements: &dyn Fn(&mut dyn Serializer) -> Result<(), Fault>) -> Result<(), Fault> {
        let mut inner = Collector::default();
        elements(&mut inner)?;
        self.found.push(inner.found.concat());
        Ok(())
    }
    fn write_text(&mut self, text: &str) -> Result<(), Fault> {
        if text.is_empty() {
            return Err(Fault("empty".into()));
        }
        self.found.push(text.to_string());
        Ok(())
    }
}

#[derive(Default)]
pub struct Json {
    out: String,
}

impl Serializer for Json {
    fn write_list(&mut self, schema: &Schema, elements: &dyn Fn(&mut dyn Serializer) -> Result<(), Fault>) -> Result<(), Fault> {
        self.out.push_str(&schema.name);
        self.out.push('[');
        let mut each = Collector::default();
        elements(&mut each)?;
        self.out.push_str(&each.found.join(","));
        self.out.push(']');
        Ok(())
    }
    fn write_text(&mut self, text: &str) -> Result<(), Fault> {
        if text.is_empty() {
            return Err(Fault("empty".into()));
        }
        self.out.push_str(text);
        self.out.push(',');
        Ok(())
    }
}

pub struct Lines {
    at: Vec<u32>,
}

impl Deserializer for Lines {
    fn read_all(&mut self, schema: &Schema, consumer: &mut dyn FnMut(&Schema, &mut dyn Deserializer) -> Result<(), Fault>) -> Result<(), Fault> {
        while let Some(n) = self.at.pop() {
            consumer(schema, &mut Lines { at: vec![n] })?;
        }
        Ok(())
    }
    fn read_number(&mut self) -> Result<u32, Fault> {
        self.at.pop().ok_or(Fault("ended".into()))
    }
}

fn write(names: &[String], to: &mut dyn Serializer) -> Result<(), Fault> {
    to.write_list(&Schema { name: "names".into() }, &|s| {
        for n in names {
            s.write_text(n)?;
        }
        Ok(())
    })
}

fn read(from: &mut dyn Deserializer) -> Result<Vec<u32>, Fault> {
    let mut found = Vec::new();
    from.read_all(&Schema { name: "n".into() }, &mut |schema, d| {
        found.push(d.read_number()? + schema.name.len() as u32);
        Ok(())
    })?;
    Ok(found)
}

pub fn run() -> String {
    let mut j = Json::default();
    let first = write(&["a".to_string(), "b".to_string()], &mut j);
    let second = write(&["c".to_string(), String::new()], &mut j);
    format!("{:?} {:?} {} {:?}", first, second, j.out, read(&mut Lines { at: vec![1, 2, 3] }))
}
