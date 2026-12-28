//! A value given to a function that may hold a lent slice, whose arms hand its parts to a method that writes: protobuf's
//! `write_unknown_no_tag(&mut self, unknown: UnknownValueRef)`. Beside it one that is looked at twice, and one in a loop.
#[derive(Clone, Debug)]
enum Value<'a> {
    Num(u64),
    Bytes(&'a [u8]),
}

struct Output {
    list: Vec<u8>,
}

impl Output {
    fn bytes(&mut self, b: &[u8]) -> Result<(), String> {
        if b.is_empty() {
            return Err("empty".to_string());
        }
        self.list.extend_from_slice(b);
        Ok(())
    }
    fn number(&mut self, n: u64) -> Result<(), String> {
        self.list.push(n as u8);
        Ok(())
    }
    fn value(&mut self, value: Value) -> Result<(), String> {
        match value {
            Value::Num(n) => self.number(n),
            Value::Bytes(b) => self.bytes(b),
        }
    }
    fn size(&self, value: Value) -> usize {
        match value {
            Value::Num(_) => 1,
            Value::Bytes(b) => b.len(),
        }
    }
    fn twice(&mut self, value: Value) -> usize {
        let first = match value {
            Value::Num(n) => n as usize,
            Value::Bytes(b) => b.len(),
        };
        match value {
            Value::Num(_) => first,
            Value::Bytes(b) => first + b[0] as usize,
        }
    }
    fn often(&self, value: Value) -> usize {
        let mut sum = 0;
        for i in 0..3 {
            sum += i + match value {
                Value::Num(n) => n as usize,
                Value::Bytes(b) => b.len(),
            };
        }
        sum
    }
}

fn main() {
    let mut out = Output { list: vec![] };
    let list = vec![7u8, 8];
    println!("{:?} {:?} {:?}", out.value(Value::Num(3)), out.value(Value::Bytes(&list)), out.value(Value::Bytes(&[])));
    println!("{:?} {} {}", out.list, out.size(Value::Bytes(&list)), out.size(Value::Num(9)));
    println!("{} {}", out.twice(Value::Bytes(&list)), out.twice(Value::Num(4)));
    println!("{} {}", out.often(Value::Bytes(&list)), out.often(Value::Num(4)));
}
