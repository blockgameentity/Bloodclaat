// Values read by another crate than the one with the readers.
use values::*;

fn main() {
    let bytes = [2u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let mut reader = SliceReader { bytes: &bytes, position: 0 };
    println!("{:?} at {}", reader.peek_header(), reader.position);
    println!("{:?}", BytesRef::decode_value(&mut reader, Header { length: Length(2) }));
    println!("{:?}", BytesRef::decode_value(&mut reader, Header { length: Length(6) }));
    println!("{:?} at {}", reader.read_vec(Length(3)), reader.position);
    println!("{:?} at {}", BytesRef::decode_value(&mut reader, Header { length: Length(9) }), reader.position);
    println!("{:?} {:?}", decode_as::<Number>(&bytes[..4]), decode_as::<Number>(&bytes));
    println!("{:?}", decode_as::<BytesRef>(&bytes[3..6]));
    let (a, b) = (BytesRef::new(&bytes[..2]).unwrap(), BytesRef::new(&bytes[1..3]).unwrap());
    println!("{:?} {:?}", EncodeValueRef(&a).value_cmp(&EncodeValueRef(&b)), EncodeValueRef(&"b".to_string()).value_cmp(&EncodeValueRef(&"a".to_string())));
}
