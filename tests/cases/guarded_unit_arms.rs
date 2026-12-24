#[derive(Clone, Copy)]
enum N {
    Uint,
    Sint,
    Unorm,
    Snorm,
}

fn asked(srgb: bool, seen: &mut u32) -> bool {
    *seen += 1;
    srgb
}

fn note(n: N, srgb: bool) -> String {
    let mut seen = 0;
    let mut parts: Vec<String> = Vec::new();
    match n {
        N::Uint | N::Sint => parts.push("integer".into()),
        N::Unorm if !asked(srgb, &mut seen) => parts.push("UNORM".into()),
        N::Snorm => parts.push("SNORM".into()),
        _ => {}
    }
    parts.push(seen.to_string());
    parts.join(",")
}

fn main() {
    for n in [N::Uint, N::Sint, N::Unorm, N::Snorm] {
        println!("[{}] [{}]", note(n, false), note(n, true));
    }
}
