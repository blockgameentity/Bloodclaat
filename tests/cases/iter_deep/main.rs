mod outer {
    pub mod inner {
        pub fn made(v: &[u32], by: u32) -> u32 {
            let near = crate::beside::deeper::first_two(v.iter().map(|x| {
                println!("near {x}");
                x * by
            }));
            let far = iter_deep_takes::far::farther::total(v.iter().filter(|x| {
                println!("far {x}");
                **x > by
            }).copied());
            near * 1000 + far
        }
    }
}

mod beside {
    pub mod deeper {
        pub fn first_two(mut x: impl Iterator<Item = u32>) -> u32 {
            let a = x.next().unwrap_or(0);
            let b = x.next().unwrap_or(0);
            a * 100 + b
        }
    }
}

fn main() {
    println!("{}", outer::inner::made(&[1, 2, 3, 4], 2));
}
