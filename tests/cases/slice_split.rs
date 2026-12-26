fn main() {
    let envs: [&[u8]; 4] = [b"A=1\0LOG=x\0B=2\0", b"", b"\0\0", b"LOG=only"];
    for env in envs {
        let found = env.split(|b| *b == 0).find_map(|kv| kv.strip_prefix(b"LOG="));
        println!("{found:?}");
        for (i, part) in env.split(|b| *b == 0).enumerate() {
            println!("{i} {part:?}");
        }
        println!("{}", env.to_vec().split(|b| *b == b'=').count());
    }
    let separators = [b'/', b'\\'];
    for part in b"a\\b//c".split(|c| separators.contains(c)) {
        println!("{part:?}");
    }
}
