use store::{Matched, Matches, Value};

pub fn run() -> String {
    let m = Matches { args: vec![Matched { vals: vec![vec![], vec![Value::new(7u8), Value::new(8u8)]] }, Matched { vals: vec![] }] };
    format!("{:?} {:?} {:?}", m.try_get_one::<u8>(0), m.try_get_one::<u8>(1), m.try_get_one::<u16>(0))
}
