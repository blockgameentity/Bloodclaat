// serde's `#[serde(flatten)]`: the map being written is lent in a struct to the field's own `serialize`,
// which makes another holder of it and hands that back member by member, and the map goes on after it.
trait Serialize {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
}

trait Serializer: Sized {
    type Ok;
    type Error;
    type SerializeMap: SerializeMap<Ok = Self::Ok, Error = Self::Error>;
    type SerializeStruct: SerializeStruct<Ok = Self::Ok, Error = Self::Error>;
    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error>;
    fn serialize_map(self) -> Result<Self::SerializeMap, Self::Error>;
    fn serialize_struct(self, name: &'static str, len: usize) -> Result<Self::SerializeStruct, Self::Error>;
}

trait SerializeMap {
    type Ok;
    type Error;
    fn serialize_entry<V: Serialize + ?Sized>(&mut self, key: &str, value: &V) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

trait SerializeStruct {
    type Ok;
    type Error;
    fn serialize_field<V: Serialize + ?Sized>(&mut self, key: &'static str, value: &V) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

impl Serialize for u64 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(*self)
    }
}

struct Json {
    out: String,
}

enum Compound<'a> {
    Map { ser: &'a mut Json, first: bool },
}

impl<'a> Serializer for &'a mut Json {
    type Ok = ();
    type Error = String;
    type SerializeMap = Compound<'a>;
    type SerializeStruct = Compound<'a>;
    fn serialize_u64(self, v: u64) -> Result<(), String> {
        if v == 13 {
            return Err("unlucky".to_string());
        }
        self.out.push_str(&v.to_string());
        Ok(())
    }
    fn serialize_map(self) -> Result<Compound<'a>, String> {
        self.out.push('{');
        Ok(Compound::Map { ser: self, first: true })
    }
    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Compound<'a>, String> {
        self.serialize_map()
    }
}

impl<'a> SerializeMap for Compound<'a> {
    type Ok = ();
    type Error = String;
    fn serialize_entry<V: Serialize + ?Sized>(&mut self, key: &str, value: &V) -> Result<(), String> {
        match self {
            Compound::Map { ser, first } => {
                if !*first {
                    ser.out.push(',');
                }
                *first = false;
                ser.out.push_str(key);
                ser.out.push(':');
                value.serialize(&mut **ser)
            }
        }
    }
    fn end(self) -> Result<(), String> {
        match self {
            Compound::Map { ser, .. } => ser.out.push('}'),
        }
        Ok(())
    }
}

impl<'a> SerializeStruct for Compound<'a> {
    type Ok = ();
    type Error = String;
    fn serialize_field<V: Serialize + ?Sized>(&mut self, key: &'static str, value: &V) -> Result<(), String> {
        SerializeMap::serialize_entry(self, key, value)
    }
    fn end(self) -> Result<(), String> {
        SerializeMap::end(self)
    }
}

struct FlatMap<'a, M: 'a>(&'a mut M);

impl<'a, M: SerializeMap + 'a> Serializer for FlatMap<'a, M> {
    type Ok = ();
    type Error = M::Error;
    type SerializeMap = FlatEntries<'a, M>;
    type SerializeStruct = FlatFields<'a, M>;
    fn serialize_u64(self, v: u64) -> Result<(), M::Error> {
        self.0.serialize_entry("bare", &v)
    }
    fn serialize_map(self) -> Result<FlatEntries<'a, M>, M::Error> {
        Ok(FlatEntries(self.0))
    }
    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<FlatFields<'a, M>, M::Error> {
        Ok(FlatFields(self.0))
    }
}

struct FlatEntries<'a, M: 'a>(&'a mut M);

impl<'a, M: SerializeMap + 'a> SerializeMap for FlatEntries<'a, M> {
    type Ok = ();
    type Error = M::Error;
    fn serialize_entry<V: Serialize + ?Sized>(&mut self, key: &str, value: &V) -> Result<(), M::Error> {
        self.0.serialize_entry(key, value)
    }
    fn end(self) -> Result<(), M::Error> {
        Ok(())
    }
}

struct FlatFields<'a, M: 'a>(&'a mut M);

impl<'a, M: SerializeMap + 'a> SerializeStruct for FlatFields<'a, M> {
    type Ok = ();
    type Error = M::Error;
    fn serialize_field<V: Serialize + ?Sized>(&mut self, key: &'static str, value: &V) -> Result<(), M::Error> {
        self.0.serialize_entry(key, value)
    }
    fn end(self) -> Result<(), M::Error> {
        Ok(())
    }
}

struct Report {
    cores: u64,
    free: u64,
}

impl Serialize for Report {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = Serializer::serialize_struct(serializer, "Report", 2)?;
        SerializeStruct::serialize_field(&mut state, "cores", &self.cores)?;
        SerializeStruct::serialize_field(&mut state, "free", &self.free)?;
        SerializeStruct::end(state)
    }
}

struct Seen {
    before: u64,
    report: Report,
    age: u64,
}

impl Serialize for Seen {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = Serializer::serialize_map(serializer)?;
        SerializeMap::serialize_entry(&mut state, "before", &self.before)?;
        Serialize::serialize(&&self.report, FlatMap(&mut state))?;
        SerializeMap::serialize_entry(&mut state, "age", &self.age)?;
        SerializeMap::end(state)
    }
}

impl<T: Serialize + ?Sized> Serialize for &T {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(serializer)
    }
}

fn show<T: Serialize>(value: &T) {
    let mut json = Json { out: String::new() };
    match value.serialize(&mut json) {
        Ok(()) => println!("{}", json.out),
        Err(e) => println!("{e} after {}", json.out),
    }
}

fn main() {
    show(&Report { cores: 8, free: 3 });
    show(&Seen { before: 1, report: Report { cores: 16, free: 5 }, age: 70 });
    show(&Seen { before: 1, report: Report { cores: 16, free: 13 }, age: 70 });
}
