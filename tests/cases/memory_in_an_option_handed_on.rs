//! A slice made from an address where a condition holds, handed on as the `Option` that `then` makes.
fn tile(memory: &mut [u8], rows: &[u8]) -> Result<usize, u8> {
    if rows.len() > memory.len() {
        return Err(9);
    }
    for (to, from) in memory.iter_mut().zip(rows) {
        *to = from + 1;
    }
    Ok(rows.len())
}

fn retile(rows: &[u8], into: Option<&mut [u8]>, twice: bool) -> Result<Vec<u8>, &'static str> {
    if let Some(memory) = into {
        tile(memory, rows).map_err(|_| "refused")?;
        if twice {
            memory[0] = 200;
        }
    }
    Ok(rows.to_vec())
}

fn put(base: *mut u8, n: usize, mapped: bool) -> Result<usize, &'static str> {
    let into = mapped.then(|| {
        // SAFETY: the caller's memory.
        unsafe { std::slice::from_raw_parts_mut(base.add(1), n) }
    });
    if mapped {
        println!("mapped");
    }
    let rows = retile(&[7, 8, 9], into, n > 4)?;
    Ok(rows.len())
}

fn main() {
    let mut memory = [0u32; 4];
    let base = memory.as_mut_ptr().cast::<u8>();
    let show = || {
        println!("{:?}", unsafe {
            std::slice::from_raw_parts(base as *const u8, 8)
        })
    };
    println!("{:?}", put(base, 4, true));
    show();
    println!("{:?}", put(base, 5, true));
    show();
    println!("{:?} {:?}", put(base, 2, true), put(base, 6, false));
    show();
}
