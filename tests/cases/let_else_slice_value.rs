fn part(code: &[u8], from: usize) -> Option<&[u8]> {
    code.get(from..from + 3)
}

fn decode(code: &[u8]) -> Option<u8> {
    let &[rex @ 0x48..=0x4f, 0x39, modrm] = code.get(1..4)? else {
        return None;
    };
    let &[jcc, rel] = code.get(4..6)? else {
        return None;
    };
    let [first, ..] = part(code, 0)? else {
        return Some(0);
    };
    Some(rex.wrapping_add(modrm).wrapping_add(jcc).wrapping_add(rel).wrapping_add(*first))
}

fn main() {
    println!("{:?}", decode(&[1, 0x48, 0x39, 0xc0, 0x72, 0xf4]));
    println!("{:?}", decode(&[1, 0x50, 0x39, 0xc0, 0x72, 0xf4]));
    println!("{:?}", decode(&[1, 0x4c, 0x39, 0xc1]));
    println!("{:?}", decode(&[1, 0x4f]));
}
