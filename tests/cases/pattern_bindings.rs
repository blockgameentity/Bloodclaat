struct Heap {
    local: bool,
    size: u64,
}

fn uma(heaps: &[Heap]) -> bool {
    matches!(heaps, [h] if h.local && h.size >= 4)
}


fn sum(list: &[u32]) -> u32 {
    if list.len() > 0 && let [a, c] = &list[..] && let Some(x) = a.checked_add(1) && let Some(y) = c.checked_add(2) {
        return x + y;
    }
    0
}

fn both(pair: (u32, Option<u32>)) -> bool {
    matches!(pair, (0, Some(_)) | (1, None))
}

fn second(pair: (u32, Option<u32>)) -> u32 {
    match pair {
        _ if matches!(&pair, (a, Some(b)) if *a < *b) => 1,
        _ => 0,
    }
}
fn pairs(shaders: &[(&str, u32)]) -> bool {
    matches!(shaders, [(a, _), (b, n)] if *a == "pixel" && *b == "mesh" && *n > 0)
}

fn walk(mut f: impl FnMut(u32, [u32; 4])) {
    f(1, [1, 2, 3, 4]);
}

fn main() {
    let h = [Heap { local: true, size: 8 }];
    let two = [Heap { local: true, size: 8 }, Heap { local: false, size: 1 }];
    println!("{} {}", uma(&h), uma(&two));
    println!("{} {}", sum(&[1, 2]), sum(&[1]));
    println!("{} {} {}", both((0, Some(3))), both((1, None)), both((0, None)));
    println!("{} {}", second((1, Some(2))), second((3, Some(2))));
    println!("{} {}", pairs(&[("pixel", 1), ("mesh", 2)]), pairs(&[("pixel", 1), ("x", 2)]));
    walk(|_, [_, _, before, after]| println!("{before} {after}"));
    let mut found = 0;
    walk(|_, [first, _, _, last]| {
        if first < last {
            found = last;
        }
    });
    println!("{found}");
}
