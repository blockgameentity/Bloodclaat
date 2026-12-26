//! A blanket implementation whose method has a type parameter of its own, `impl Writer`, called by a
//! default method of its trait, as `der`'s `Encode`.
pub trait Writer {
    fn write(&mut self, bytes: &[u8]) -> Result<(), String>;
}

pub struct SliceWriter {
    held: Vec<u8>,
    room: usize,
}

impl Writer for SliceWriter {
    fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        if self.held.len() + bytes.len() > self.room {
            return Err(format!("no room for {}", bytes.len()));
        }
        self.held.extend_from_slice(bytes);
        Ok(())
    }
}

pub trait Tagged {
    fn tag(&self) -> u8;
}

pub trait EncodeValue {
    fn value_len(&self) -> usize;
    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), String>;
}

pub trait Encode {
    fn encoded_len(&self) -> usize;
    fn encode(&self, encoder: &mut impl Writer) -> Result<(), String>;
    fn encode_to(&self, room: usize) -> Result<Vec<u8>, String> {
        let mut writer = SliceWriter { held: Vec::new(), room };
        self.encode(&mut writer)?;
        Ok(writer.held)
    }
}

impl<T> Encode for T
where
    T: EncodeValue + Tagged,
{
    fn encoded_len(&self) -> usize {
        self.value_len() + 2
    }

    fn encode(&self, writer: &mut impl Writer) -> Result<(), String> {
        writer.write(&[self.tag(), self.value_len() as u8])?;
        self.encode_value(writer)
    }
}

impl Tagged for u16 {
    fn tag(&self) -> u8 {
        2
    }
}

impl EncodeValue for u16 {
    fn value_len(&self) -> usize {
        2
    }
    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), String> {
        writer.write(&self.to_be_bytes())
    }
}

pub struct Extension {
    id: u16,
    critical: bool,
}

impl Tagged for Extension {
    fn tag(&self) -> u8 {
        48
    }
}

impl EncodeValue for Extension {
    fn value_len(&self) -> usize {
        self.id.encoded_len() + 1
    }
    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), String> {
        self.id.encode(writer)?;
        writer.write(&[self.critical as u8])
    }
}

impl<T: Encode> Tagged for Vec<T> {
    fn tag(&self) -> u8 {
        49
    }
}

impl<T: Encode> EncodeValue for Vec<T> {
    fn value_len(&self) -> usize {
        self.iter().map(|e| e.encoded_len()).sum()
    }
    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), String> {
        for elem in self.iter() {
            elem.encode(writer)?;
        }
        Ok(())
    }
}

fn main() {
    println!("{:?}", 258u16.encode_to(9));
    println!("{:?}", 258u16.encode_to(3));
    let one = Extension { id: 7, critical: true };
    println!("{:?} {}", one.encode_to(20), one.encoded_len());
    let all = vec![one, Extension { id: 700, critical: false }];
    let mut writer = SliceWriter { held: Vec::new(), room: 12 };
    println!("{:?} {}", all.encode_value(&mut writer), all.value_len());
    println!("{:?} {:?}", all.encode_value(&mut writer), writer.held);
}
