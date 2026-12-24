fn one(color: &[(u32, u8, u32)]) -> Option<u32> {
    let &[(image, _, format)] = color else { return None };
    Some(image + format)
}

fn cmp(code: &[u8]) -> Option<u8> {
    let &[rex, 0x39, modrm] = code.get(1..4)? else {
        return None;
    };
    Some(rex | modrm)
}

fn tail(insts: &Vec<u32>) -> u32 {
    let [.., mask, branch] = insts.as_slice() else { return 0 };
    mask * 10 + branch
}

fn clip(rects: &[[i32; 4]], loaded: &Vec<[u32; 3]>) -> i32 {
    let mut n = 0;
    for &[l, t, r, b] in rects {
        n += (r - l) * (b - t);
    }
    for &[a, b, c] in loaded {
        n += (a + b * c) as i32;
    }
    for (i, &[a, _]) in [[1, 2], [3, 4]].iter().enumerate() {
        n += a * i as i32;
    }
    n
}

fn pairs(r: &[[u32; 2]]) -> Vec<(u32, u32)> {
    r.iter().map(|&[a, b]| (b, a)).collect()
}

fn all(pattern: &[[u32; 3]], bits: usize) -> bool {
    pattern[..bits].iter().enumerate().all(|(b, &[px, py, pz])| px + py + pz > b as u32)
}

fn main() {
    println!("{:?} {:?}", one(&[(1, 0, 2)]), one(&[]));
    println!("{:?} {:?} {:?}", cmp(&[0, 1, 0x39, 4]), cmp(&[0, 1, 2, 4]), cmp(&[]));
    println!("{} {}", tail(&vec![1, 2, 3]), tail(&vec![1]));
    println!("{}", clip(&[[0, 0, 2, 3]], &vec![[1, 2, 3]]));
    println!("{:?}", pairs(&[[1, 2], [3, 4]]));
    println!("{}", all(&[[1, 0, 0], [1, 1, 0], [0, 0, 0]], 2));
}
