//! `char::encode_utf8` into buffers that are looked at afterwards.
struct Range {
    start: u32,
    end: u32,
}

impl Range {
    fn encode(&self, start: &mut [u8], end: &mut [u8]) -> usize {
        let cs = char::from_u32(self.start).unwrap();
        let ce = char::from_u32(self.end).unwrap();
        let ss = cs.encode_utf8(start);
        let se = ce.encode_utf8(end);
        assert_eq!(ss.len(), se.len());
        ss.len()
    }
}

fn main() {
    for (s, e) in [(0, 0x7f), (0x80, 0x7ff), (0x800, 0xffff), (0x10000, 0x10ffff)] {
        let mut start = [9; 4];
        let mut end = [9; 4];
        let n = Range { start: s, end: e }.encode(&mut start, &mut end);
        println!("{n} {start:?} {end:?} {:?}", &end[..n]);
    }
    let mut line = vec![b'-'; 8];
    let len = 'é'.encode_utf8(&mut line[3..]).len();
    println!("{len} {line:?}");
    println!("{}", 'x'.encode_utf8(&mut line));
    println!("{line:?}");
    let mut small = [0; 2];
    '€'.encode_utf8(&mut small);
}
