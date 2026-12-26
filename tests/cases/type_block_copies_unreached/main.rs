use u::Describe;

fn through<D: Describe>(d: &D) -> String {
    d.describe()
}

pub fn run() -> String {
    let a = u::Wrap { value: 3u32 };
    let b = u::Wrap { value: "x" };
    format!("{} {} {}", through(&a), a.describe(), through(&b))
}
