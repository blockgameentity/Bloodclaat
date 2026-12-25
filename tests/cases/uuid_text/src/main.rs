//! `Uuid` as text: `uuid`'s four adapters, both cases, widths, a buffer the program reads, and back.
//@ gaps-in: uuid
use uuid::Uuid;

fn main() {
    let some = Uuid::from_bytes([0x93, 0x6d, 0xa0, 0x1f, 0x9a, 0xbd, 0x4d, 0x9d, 0x80, 0xc7, 0x02, 0xaf, 0x85, 0xc8, 0x22, 0xa8]);
    for id in [Uuid::nil(), some, Uuid::max()] {
        println!("{id} {id:?} {id:x} {id:X} {}", id.to_string());
        println!("{} {:X} {}", id.hyphenated(), id.hyphenated(), id.as_hyphenated());
        println!("{} {:X} {}", id.simple(), id.simple(), id.as_simple());
        println!("{} {:X}", id.braced(), id.braced());
        println!("{} {:X}", id.urn(), id.urn());
    }
    println!("[{some:>40}] [{:<40}] [{some:.8}]", some.simple());

    let mut buffer = [b'!'; 48];
    let lower = some.hyphenated().encode_lower(&mut buffer).to_string();
    println!("{lower} {}", String::from_utf8_lossy(&buffer));
    let upper = some.simple().encode_upper(&mut buffer).len();
    println!("{upper} {}", String::from_utf8_lossy(&buffer));
    println!("{}", some.urn().encode_lower(&mut Uuid::encode_buffer()));
    println!("{}", some.braced().encode_upper(&mut Uuid::encode_buffer()));

    for text in [some.to_string(), some.simple().to_string(), some.braced().to_string(), some.urn().to_string()] {
        println!("{}", Uuid::parse_str(&text).is_ok_and(|back| back == some));
    }
}
